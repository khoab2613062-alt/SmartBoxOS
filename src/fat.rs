//! FAT16 superfloppy, backed only by a newly created RAM file in device mode.
use std::io::{self, Seek, SeekFrom, Write};

pub const MIB: u64 = 1024 * 1024;
#[derive(Debug, Clone, Copy)]
pub struct Geometry { pub sectors: u32, pub spc: u8, pub spf: u16, pub data: u32, pub clusters: u32 }
pub fn geometry(mib: u64) -> io::Result<Geometry> {
    if ![64,128,256,512,1024].contains(&mib) { return Err(io::Error::new(io::ErrorKind::InvalidInput,"size must be 64/128/256/512/1024 MiB")); }
    let sectors = (mib*MIB/512) as u32;
    for spc in [4u8,8,16,32,64] {
        for spf in 1u16..=256 {
            let data = 1+2*u32::from(spf)+32;
            let clusters = (sectors-data)/u32::from(spc);
            if (4085..=65524).contains(&clusters) && u32::from(spf)*256 >= clusters+2 {
                return Ok(Geometry { sectors, spc, spf, data, clusters });
            }
        }
    }
    Err(io::Error::new(io::ErrorKind::InvalidInput,"no FAT16 geometry"))
}
fn w16(b: &mut [u8], n: usize, x: u16) { b[n..n+2].copy_from_slice(&x.to_le_bytes()); }
fn w32(b: &mut [u8], n: usize, x: u32) { b[n..n+4].copy_from_slice(&x.to_le_bytes()); }
fn entry(b: &mut [u8], name: &[u8;11], attr: u8, first: u16, size: u32) {
    b[..11].copy_from_slice(name); b[11]=attr; w16(b,26,first); w32(b,28,size);
}
pub fn create(file: &mut std::fs::File, mib: u64) -> io::Result<()> {
    let g=geometry(mib)?;
    file.set_len(mib*MIB)?;
    let cluster_bytes=u32::from(g.spc)*512;
    let bench_clusters=(g.clusters-1)*3/4;
    let bench_bytes=bench_clusters*cluster_bytes;
    let mut boot=[0u8;512]; boot[..3].copy_from_slice(&[0xeb,0x3c,0x90]); boot[3..11].copy_from_slice(b"S9STORE ");
    w16(&mut boot,11,512); boot[13]=g.spc; w16(&mut boot,14,1); boot[16]=2; w16(&mut boot,17,512);
    boot[21]=0xf8; w16(&mut boot,22,g.spf); w16(&mut boot,24,32); w16(&mut boot,26,64); w32(&mut boot,32,g.sectors);
    boot[36]=0x80; boot[38]=0x29; w32(&mut boot,39,0x53393032); boot[43..54].copy_from_slice(b"S9RAMTEST  "); boot[54..62].copy_from_slice(b"FAT16   "); boot[510..].copy_from_slice(&[0x55,0xaa]);
    let mut fat=vec![0u8;usize::from(g.spf)*512]; w16(&mut fat,0,0xfff8); w16(&mut fat,2,0xffff); w16(&mut fat,4,0xffff);
    for i in 3..3+bench_clusters { w16(&mut fat,(i*2) as usize,if i==2+bench_clusters {0xffff} else {(i+1) as u16}); }
    let msg=b"StorageOS v0.2 Rust Edition\r\nRAM-only USB test. Data is lost after cleanup or reboot.\r\nBENCH.BIN contains deterministic test data, not UFS data.\r\n";
    let mut root=vec![0u8;32*512]; entry(&mut root[..32],b"S9RAMTEST  ",8,0,0); entry(&mut root[32..64],b"README  TXT",0x20,2,msg.len() as u32); entry(&mut root[64..96],b"BENCH   BIN",0x20,3,bench_bytes);
    file.seek(SeekFrom::Start(0))?; file.write_all(&boot)?; file.write_all(&fat)?; file.write_all(&fat)?; file.write_all(&root)?; file.write_all(msg)?;
    file.seek(SeekFrom::Start(u64::from(g.data)*512+u64::from(cluster_bytes)))?;
    // Fill the actual file, not just sparse zero pages, to test RAM-backed reads.
    let mut seed=0x9e3779b97f4a7c15u64; let mut buf=vec![0u8;MIB as usize]; let mut remaining=u64::from(bench_bytes);
    while remaining>0 { let n=remaining.min(MIB) as usize; for chunk in buf[..n].chunks_mut(8) { seed^=seed<<13; seed^=seed>>7; seed^=seed<<17; let len=chunk.len(); chunk.copy_from_slice(&seed.to_le_bytes()[..len]); } file.write_all(&buf[..n])?; remaining-=n as u64; }
    file.sync_all()
}
#[cfg(test)] mod tests {
    use super::*; use std::io::Read;
    #[test] fn valid_geometries() { for m in [64,128,256,512,1024] { let g=geometry(m).unwrap(); assert!((4085..65525).contains(&g.clusters)); assert!(u32::from(g.spf)*256>=g.clusters+2); } assert!(geometry(6).is_err()); }
    #[test] fn actual_image() { let p=std::env::temp_dir().join(format!("s9-fat-test-{}.img",std::process::id())); let mut f=std::fs::OpenOptions::new().read(true).write(true).create_new(true).open(&p).unwrap(); create(&mut f,64).unwrap(); assert_eq!(f.metadata().unwrap().len(),64*MIB); f.seek(SeekFrom::Start(510)).unwrap(); let mut sig=[0;2]; f.read_exact(&mut sig).unwrap(); assert_eq!(sig,[0x55,0xaa]); let g=geometry(64).unwrap(); f.seek(SeekFrom::Start(u64::from(g.data)*512+u64::from(g.spc)*512)).unwrap(); let mut b=[0;32]; f.read_exact(&mut b).unwrap(); assert!(b.iter().any(|&x|x!=0)); drop(f); std::fs::remove_file(p).unwrap(); }
}
