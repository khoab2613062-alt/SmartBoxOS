mod fat;
mod policy;
use std::{env,fs,io,path::{Path,PathBuf},process::{Command,ExitCode},thread,time::{Duration,Instant}};
use std::os::unix::fs::{symlink,OpenOptionsExt};
const BASE:&str="/tmp/storageos-v02";
const IMAGE:&str="/tmp/storageos-v02/ram.img";
const GADGET:&str="storageos_v02";
fn err(s:impl Into<String>)->io::Error { io::Error::new(io::ErrorKind::Other,s.into()) }
fn read(p:impl AsRef<Path>)->io::Result<String> { Ok(fs::read_to_string(p)?.trim().to_owned()) }
fn opt(p:impl AsRef<Path>)->String { read(p).unwrap_or_else(|_|"unavailable".into()) }
fn cmd(name:&str,args:&[&str])->io::Result<String> { let out=Command::new(name).args(args).output()?; if !out.status.success(){return Err(err(format!("{name} failed")));} Ok(String::from_utf8_lossy(&out.stdout).trim().into()) }
fn prop(name:&str)->String { cmd("getprop",&[name]).unwrap_or_default() }
fn dirs(p:&Path)->io::Result<Vec<PathBuf>> { let mut v=Vec::new(); for e in fs::read_dir(p)? { let p=e?.path(); if p.is_dir(){v.push(p);} } v.sort(); Ok(v) }
fn mount_type(path:&Path,mounts:&str)->Option<String> {
    mounts.lines().filter_map(|l| { let a:Vec<_>=l.split_whitespace().collect(); if a.len()<3 || !path.starts_with(Path::new(a[1])) {None} else {Some((a[1].len(),a[2]))} }).max_by_key(|(n,_)|*n).map(|(_,t)|t.to_owned())
}
fn available()->io::Result<u64> { let m=read("/proc/meminfo")?; m.lines().find_map(|l|l.strip_prefix("MemAvailable:").and_then(|v|v.split_whitespace().next()?.parse::<u64>().ok())).map(|v|v/1024).ok_or_else(||err("MemAvailable missing; refusing allocation")) }
fn battery()->(Option<u64>,Option<i64>){ let p=Path::new("/sys/class/power_supply/battery"); (read(p.join("capacity")).ok().and_then(|v|v.parse().ok()),read(p.join("temp")).ok().and_then(|v|v.parse().ok())) }
fn power_guard()->io::Result<()> { let (b,t)=battery(); if b.map(|v|v<15).unwrap_or(false) {return Err(err("battery below 15%; stop RAM test"));} if t.map(|v|v>=450).unwrap_or(false){return Err(err("battery temp >= 45 C (or unsupported units); stop RAM test"));} Ok(()) }
fn report(){ let (b,t)=battery(); println!("battery_percent={b:?} battery_temp_deci_c={t:?}"); if let Ok(a)=available(){println!("available_mib={a} cache_advisory={:?}",policy::plan(a,b,t));} }
fn probe()->io::Result<()> {
    println!("StorageOS 0.3 read-only probe\nmodel={} device={} build={} twrp={}",prop("ro.product.model"),prop("ro.product.device"),prop("ro.build.product"),prop("ro.twrp.version"));
    for p in ["/proc/version","/proc/meminfo","/proc/partitions","/proc/mounts"] { println!("=== {p} ===\n{}",opt(p)); }
    report();
    for p in dirs(Path::new("/sys/class/udc")).unwrap_or_default() { println!("UDC {} state={} speed={} max={}",p.display(),opt(p.join("state")),opt(p.join("current_speed")),opt(p.join("maximum_speed"))); }
    for root in ["/config/usb_gadget","/sys/kernel/config/usb_gadget"] { for p in dirs(Path::new(root)).unwrap_or_default(){ println!("gadget {} UDC={}",p.display(),opt(p.join("UDC"))); if let Ok(d)=dirs(&p.join("functions")){for f in d{println!("function {}",f.display());}} } }
    for p in dirs(Path::new("/sys/class/thermal")).unwrap_or_default(){if p.file_name().and_then(|n|n.to_str()).unwrap_or("").starts_with("thermal_zone"){ println!("thermal {} {} raw={}",p.display(),opt(p.join("type")),opt(p.join("temp"))); }}
    for p in dirs(Path::new("/sys/block")).unwrap_or_default(){println!("block {} sectors={} logical_block={} scheduler={}",p.display(),opt(p.join("size")),opt(p.join("queue/logical_block_size")),opt(p.join("queue/scheduler")));}
    Ok(())
}
fn guard(mib:u64)->io::Result<()> {
    if cmd("id",&["-u"])?!="0" {return Err(err("root required"));}
    if prop("ro.product.device")!="star2lte" && prop("ro.build.product")!="star2lte" {return Err(err("verified star2lte required"));}
    if prop("ro.twrp.version").is_empty(){return Err(err("TWRP required"));}
    // Inspect process names, rather than treating a missing pidof as proof.
    for e in fs::read_dir("/proc")? { let p=e?.path(); if p.file_name().and_then(|n|n.to_str()).and_then(|n|n.parse::<u32>().ok()).is_some(){let n=opt(p.join("comm")); if n=="zygote" || n=="zygote64" || n=="system_server" {return Err(err("Android framework is running"));}} }
    let base=Path::new(BASE); if fs::canonicalize(base)?!=base || !fs::symlink_metadata(base)?.is_dir(){return Err(err("unsafe RAM directory"));}
    let mounts=read("/proc/mounts")?;
    if !matches!(mount_type(base,&mounts).as_deref(),Some("tmpfs"|"ramfs"|"rootfs")){return Err(err("RAM backing not verified"));}
    if available()? < mib*2+256{return Err(err("not enough available RAM"));}
    power_guard()
}
fn put(p:impl AsRef<Path>,v:&str)->io::Result<()> { let p=p.as_ref(); fs::write(p,format!("{v}\n")).map_err(|e|err(format!("write {}: {e}",p.display()))) }
fn has_adb(g:&Path)->bool {
    dirs(&g.join("configs")).unwrap_or_default().iter().any(|c|fs::read_dir(c).ok().into_iter().flatten().filter_map(Result::ok).any(|e|fs::read_link(e.path()).ok().and_then(|p|p.file_name().map(|n|n.to_string_lossy().into_owned())).map(|n|n=="ffs.adb").unwrap_or(false)))
}
fn topology()->io::Result<(PathBuf,PathBuf,String)> {
    let mounts=read("/proc/mounts")?;
    let root=["/config/usb_gadget","/sys/kernel/config/usb_gadget"].iter().map(|p|Path::new(*p)).find(|p|p.is_dir()&&mount_type(p,&mounts).as_deref()==Some("configfs")).ok_or_else(||err("mounted ConfigFS USB gadget unavailable"))?;
    let controllers=dirs(Path::new("/sys/class/udc"))?; if controllers.len()!=1{return Err(err("exactly one UDC required"));}
    let udc=controllers[0].file_name().and_then(|s|s.to_str()).ok_or_else(||err("invalid UDC"))?.to_owned();
    let mut bound=Vec::new(); for g in dirs(root)?{let b=read(g.join("UDC"))?; if !b.is_empty(){bound.push((g,b));}}
    if bound.len()!=1 || bound[0].1!=udc || !has_adb(&bound[0].0){return Err(err("single bound ConfigFS ADB gadget required; legacy layouts unsupported"));}
    Ok((root.to_path_buf(),bound.remove(0).0,udc))
}
struct Session {g:PathBuf,old:PathBuf,udc:String,created:bool,switched:bool,image:bool}
impl Session {
    fn cleanup(&mut self)->io::Result<()> {
        // Never unbind another gadget or remove non-owned files.
        if self.created {
            let attr=self.g.join("UDC"); let current=read(&attr)?;
            if !current.is_empty(){if current!=self.udc{return Err(err("unexpected test UDC; stop cleanup"));} put(&attr,"")?;}
        }
        // Restore connectivity before removing the unbound test gadget.
        if self.switched {let p=self.old.join("UDC"); let b=read(&p)?; if b.is_empty(){put(&p,&self.udc)?;} else if b!=self.udc{return Err(err("old gadget UDC changed"));} if read(&p)?!=self.udc{return Err(err("ADB binding not restored"));} self.switched=false; println!("old_udc_restored=true (ADB host connectivity not guaranteed)");}
        if self.created {
            let link=self.g.join("configs/c.1/mass_storage.0"); if fs::symlink_metadata(&link).is_ok(){fs::remove_file(link)?;}
            for sub in ["configs/c.1/strings/0x409","configs/c.1","functions/mass_storage.0","strings/0x409",""] {let p=self.g.join(sub); if p.exists(){fs::remove_dir(p)?;}}
            self.created=false;
        }
        if self.image {fs::remove_file(IMAGE)?;self.image=false;}
        Ok(())
    }
    fn setup(&mut self,mib:u64,writable:bool)->io::Result<()> {
        // File creation cannot overwrite a prior file or block device.
        let mut file=fs::OpenOptions::new().read(true).write(true).create_new(true).mode(0o600).open(IMAGE)?; self.image=true; fat::create(&mut file,mib)?; drop(file);
        fs::create_dir(&self.g)?; self.created=true;
        for (k,v) in [("idVendor","0x0525"),("idProduct","0xa4a5")] {put(self.g.join(k),v)?;}
        fs::create_dir(self.g.join("strings/0x409"))?;
        for (k,v) in [("serialnumber","S9RAMV02"),("manufacturer","StorageOS"),("product","S9 RAM-only Test")] {put(self.g.join("strings/0x409").join(k),v)?;}
        fs::create_dir(self.g.join("configs/c.1"))?; fs::create_dir(self.g.join("configs/c.1/strings/0x409"))?; put(self.g.join("configs/c.1/strings/0x409/configuration"),"RAM BOT")?;
        fs::create_dir(self.g.join("functions/mass_storage.0"))?;
        let lun=self.g.join("functions/mass_storage.0/lun.0"); let ro=if writable{"0"}else{"1"};
        put(lun.join("ro"),ro)?; put(lun.join("removable"),"1")?; put(lun.join("nofua"),"0")?; put(lun.join("file"),IMAGE)?;
        if read(lun.join("ro"))?!=ro || read(lun.join("nofua"))?!="0" || read(lun.join("file"))?!=IMAGE {return Err(err("LUN verification failed"));}
        symlink(self.g.join("functions/mass_storage.0"),self.g.join("configs/c.1/mass_storage.0"))?;
        if read(self.old.join("UDC"))?!=self.udc{return Err(err("old gadget changed before switch"));}
        self.switched=true; put(self.old.join("UDC"),"")?; put(self.g.join("UDC"),&self.udc)?;
        println!("RAM disk bound; size_mib={mib} writable={writable}"); Ok(())
    }
}
impl Drop for Session {fn drop(&mut self){if self.created||self.switched||self.image{if let Err(e)=self.cleanup(){eprintln!("CLEANUP FAILED: {e}; reboot recovery with hardware keys");}}}}
fn ram_test(mib:u64,seconds:u64,writable:bool)->io::Result<()> {
    fat::geometry(mib)?; if !(30..=600).contains(&seconds){return Err(err("duration 30..600 seconds required"));} guard(mib)?;
    let (root,old,udc)=topology()?; let g=root.join(GADGET); if g.exists(){return Err(err("test gadget already exists; reboot recovery"));}
    let mut s=Session{g,old,udc,created:false,switched:false,image:false};
    let run=(||->io::Result<()>{s.setup(mib,writable)?; let start=Instant::now(); let p=Path::new("/sys/class/udc").join(&s.udc); while start.elapsed()<Duration::from_secs(seconds){println!("elapsed={} state={} current_speed={} maximum_speed={}",start.elapsed().as_secs(),opt(p.join("state")),opt(p.join("current_speed")),opt(p.join("maximum_speed"))); report(); power_guard()?; let left=Duration::from_secs(seconds).saturating_sub(start.elapsed()); thread::sleep(left.min(Duration::from_secs(5)));} Ok(())})();
    let cleanup=s.cleanup(); if let Err(ref e)=cleanup{eprintln!("CLEANUP FAILED: {e}");} run.and(cleanup)
}
fn main()->ExitCode {
    let a:Vec<String>=env::args().collect(); let result=match a.get(1).map(String::as_str){
        Some("probe") if a.len()==2=>probe(),
        Some("ram-test") if a.len()==5=> (||{let mib=a[2].parse::<u64>().map_err(|_|err("invalid MiB"))?; let sec=a[3].parse::<u64>().map_err(|_|err("invalid seconds"))?; let writable=match a[4].as_str(){"ro"=>false,"rw-ram-only"=>true,_=>return Err(err("mode must be ro or rw-ram-only"))}; ram_test(mib,sec,writable)})(),
        _=>Err(err("usage: storageos probe | ram-test <64|128|256|512|1024> <30..600> <ro|rw-ram-only>"))};
    match result{Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("ERROR: {e}");ExitCode::FAILURE}}
}
#[cfg(test)] mod tests{use super::*;#[test]fn mounts(){let m="rootfs / rootfs rw 0 0\ntmp /tmp tmpfs rw 0 0\nufs /tmp/notram ext4 rw 0 0";assert_eq!(mount_type(Path::new("/tmp/storageos-v02"),m).as_deref(),Some("tmpfs"));assert_eq!(mount_type(Path::new("/tmp/notram/x"),m).as_deref(),Some("ext4"));assert_eq!(mount_type(Path::new("/tmpother/x"),m).as_deref(),Some("rootfs"));}}
