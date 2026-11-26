//! Advisory only. Never writes VM, UFS, CPU or thermal settings.
#[derive(Debug,PartialEq,Eq)]
pub struct Plan { pub read_mib:u64, pub write_mib:u64, pub reason:&'static str }
pub fn plan(available:u64, battery:Option<u64>, temp_deci_c:Option<i64>) -> Plan {
    if available<768 { return Plan { read_mib:0,write_mib:0,reason:"memory pressure" }; }
    let read_mib=((available-512)/2).min(3072)/64*64;
    let reason=match (battery,temp_deci_c) { (Some(b),Some(t)) if b>=30 && (0..450).contains(&t) => "read cache candidate; writeback disabled until persistence is validated", _=>"battery/temperature unknown or outside conservative limits" };
    Plan {read_mib,write_mib:0,reason}
}
#[cfg(test)] mod tests { use super::*; #[test] fn conservative() { assert_eq!(plan(700,Some(80),Some(300)).read_mib,0); assert_eq!(plan(5000,None,None).write_mib,0); assert!(plan(5000,Some(90),Some(300)).read_mib<=3072); assert!(plan(5000,Some(90),Some(500)).reason.contains("outside")); } }
