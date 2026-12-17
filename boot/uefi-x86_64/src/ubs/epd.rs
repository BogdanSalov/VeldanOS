//! UBS 1.0 Entry Profile Descriptor (EPD) encoder.
//!
//! This module serializes the common 136-byte EPD payload and its mandatory
//! 128-byte architecture block. It validates local invariants only; references
//! to RDR/KAD/root records must be checked by the complete CHP validator.
use super::record::{RecordHeader, RECORD_FLAG_CRITICAL, RECORD_HEADER_SIZE};

pub const EPD_TYPE_ID:u32=2;
pub const EPD_FIXED_SIZE:usize=288;
pub const EPD_TRANSLATION_RESOURCE_ENTRY_SIZE:usize=8;
pub const EPD_MAX_TRANSLATION_RESOURCES:usize=4096;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum EpdError{
 InvalidIdentity,InvalidEnum,InvalidAddressSpace,InvalidAddress,
 InvalidStack,InvalidTranslation,InvalidArchitectureBlock,
 SizeOverflow,BufferTooSmall,
}

#[derive(Clone,Copy,Debug)]
pub struct EntryProfileDescriptor<'a>{
 pub instance_id:u32,
 pub architecture_id:u16,
 pub architecture_binding_revision:u16,
 pub entry_profile_id:u32,
 pub entry_profile_major:u16,
 pub entry_profile_minor:u16,
 pub execution_mode:u16,
 pub privilege_level:u16,
 pub security_state:u16,
 pub endianness:u16,
 pub address_width_bits:u16,
 pub translation_state:u16,
 pub translation_regime_id:u16,
 pub interrupt_state:u16,
 pub exception_state:u16,
 pub cache_state:u16,
 pub coherency_state:u16,
 pub fp_state:u16,
 pub vector_state:u16,
 pub root_address_space_id:u16,
 pub root_pointer:u64,
 pub entry_address_space_id:u16,
 pub entry_address:u64,
 pub stack_address_space_id:u16,
 pub stack_usage_policy:u16,
 pub stack_pointer:u64,
 pub stack_base:u64,
 pub stack_length:u64,
 pub stack_resource_id:u64,
 pub translation_root_address_space_id:u16,
 pub translation_granule_id:u16,
 pub translation_root_address:u64,
 pub translation_root_resource_id:u64,
 /// Sorted, unique, non-zero RDR resource IDs for all active translation tables.
 pub translation_resources:&'a [u64],
 /// Exact 128-byte architecture-state block.
 pub architecture_state:&'a [u8;128],
}

impl EntryProfileDescriptor<'_>{
 pub fn encode(&self,out:&mut[u8])->Result<usize,EpdError>{
  validate(self)?;
  let list_bytes=self.translation_resources.len().checked_mul(8).ok_or(EpdError::SizeOverflow)?;
  let size=EPD_FIXED_SIZE.checked_add(list_bytes).ok_or(EpdError::SizeOverflow)?;
  if size>u32::MAX as usize{return Err(EpdError::SizeOverflow);}
  if out.len()<size{return Err(EpdError::BufferTooSmall);}
  out[..size].fill(0);
  let header=RecordHeader{type_id:EPD_TYPE_ID,schema_major:1,schema_minor:0,
   flags:RECORD_FLAG_CRITICAL,record_size:size as u32,instance_id:self.instance_id}
   .encode().map_err(|_|EpdError::InvalidIdentity)?;
  out[..RECORD_HEADER_SIZE].copy_from_slice(&header);
  put16(out,24,self.architecture_id);put16(out,26,self.architecture_binding_revision);
  put32(out,28,self.entry_profile_id);put16(out,32,self.entry_profile_major);
  put16(out,34,self.entry_profile_minor);put16(out,36,self.execution_mode);
  put16(out,38,self.privilege_level);put16(out,40,self.security_state);
  put16(out,42,self.endianness);put16(out,44,self.address_width_bits);
  put16(out,46,self.translation_state);put16(out,48,self.translation_regime_id);
  put16(out,50,self.interrupt_state);put16(out,52,self.exception_state);
  put16(out,54,self.cache_state);put16(out,56,self.coherency_state);
  put16(out,58,self.fp_state);put16(out,60,self.vector_state);
  put16(out,62,self.root_address_space_id);put64(out,64,self.root_pointer);
  put16(out,72,self.entry_address_space_id);put64(out,76,self.entry_address);
  put16(out,84,self.stack_address_space_id);put16(out,86,self.stack_usage_policy);
  put64(out,88,self.stack_pointer);put64(out,96,self.stack_base);
  put64(out,104,self.stack_length);put64(out,112,self.stack_resource_id);
  put16(out,120,self.translation_root_address_space_id);
  put16(out,122,self.translation_granule_id);put64(out,124,self.translation_root_address);
  put64(out,132,self.translation_root_resource_id);
  put16(out,140,self.translation_resources.len() as u16);
  put16(out,142,if list_bytes==0{0}else{8});
  put64(out,144,if list_bytes==0{0}else{EPD_FIXED_SIZE as u64});
  put16(out,152,self.architecture_id);put16(out,154,128);
  // entry_flags [156,160) and reserved0 [74,76) remain zero.
  out[160..288].copy_from_slice(self.architecture_state);
  for (i,id) in self.translation_resources.iter().copied().enumerate(){
   put64(out,EPD_FIXED_SIZE+i*8,id);
  }
  Ok(size)
 }
}

fn validate(e:&EntryProfileDescriptor<'_>)->Result<(),EpdError>{
 if e.instance_id==0||e.architecture_id==0||e.architecture_binding_revision==0
  ||e.entry_profile_id==0||e.entry_profile_major==0{return Err(EpdError::InvalidIdentity);}
 if !(1..=3).contains(&e.architecture_id)||e.endianness!=1
  ||!(1..=5).contains(&e.security_state)||e.execution_mode==0||e.privilege_level==u16::MAX
  ||!(1..=2).contains(&e.interrupt_state)||e.exception_state!=1
  ||e.cache_state!=1||!(1..=2).contains(&e.coherency_state)
  ||!(1..=2).contains(&e.fp_state)||!(1..=2).contains(&e.vector_state){
  return Err(EpdError::InvalidEnum);
 }
 if !(1..=5).contains(&e.root_address_space_id)
  ||e.root_address_space_id!=e.entry_address_space_id
  ||e.root_address_space_id!=e.stack_address_space_id{
  return Err(EpdError::InvalidAddressSpace);
 }
 if e.root_pointer==0||e.entry_address==0||e.stack_resource_id==0
  ||e.root_pointer&7!=0{return Err(EpdError::InvalidAddress);}
 let stack_end=e.stack_base.checked_add(e.stack_length).ok_or(EpdError::InvalidStack)?;
 if e.stack_length==0||e.stack_pointer<=e.stack_base||e.stack_pointer>stack_end
  ||e.stack_pointer&15!=0||e.stack_base&15!=0{
  return Err(EpdError::InvalidStack);
 }
 if e.stack_usage_policy!=1{return Err(EpdError::InvalidEnum);}
 if e.translation_state==1{
  if e.translation_regime_id!=0||e.translation_root_address_space_id!=0
   ||e.translation_granule_id!=0||e.translation_root_address!=0
   ||e.translation_root_resource_id!=0||!e.translation_resources.is_empty(){
   return Err(EpdError::InvalidTranslation);
  }
 }else if e.translation_state==2{
  if e.translation_regime_id==0||!(1..=5).contains(&e.translation_root_address_space_id)
   ||e.translation_granule_id==0||e.translation_root_address==0
   ||e.translation_root_resource_id==0||e.translation_resources.is_empty()
   ||e.translation_resources.len()>EPD_MAX_TRANSLATION_RESOURCES
   ||e.translation_resources.len()>u16::MAX as usize{
   return Err(EpdError::InvalidTranslation);
  }
  if e.translation_root_address_space_id!=1&&e.translation_root_address_space_id!=2{
   return Err(EpdError::InvalidAddressSpace);
  }
  let mut previous=0u64;let mut root_found=false;
  for id in e.translation_resources.iter().copied(){
   if id==0||id<=previous{return Err(EpdError::InvalidTranslation);}
   if id==e.translation_root_resource_id{root_found=true;}
   previous=id;
  }
  if !root_found{return Err(EpdError::InvalidTranslation);}
 }else{return Err(EpdError::InvalidTranslation);}
 if e.architecture_state[0..128].iter().all(|b|*b==0){
  return Err(EpdError::InvalidArchitectureBlock);
 }
 if e.architecture_id==1{
  // Initial x86_64 baseline profile: long mode, CPL0, little endian,
  // four/five-level paging represented by the common translation fields.
  if !matches!(e.entry_profile_id,0x0001_0001|0x0001_0002)
   ||e.execution_mode!=1||e.privilege_level!=0||e.endianness!=1
   ||e.root_address_space_id!=3||e.address_width_bits!=48
   ||e.translation_state!=2||!matches!(e.translation_regime_id,1|2)
   ||e.translation_root_address_space_id!=1||e.translation_granule_id!=1
   ||e.architecture_state[74..76]!=if e.translation_regime_id==1{[1,0]}else{[2,0]}{
   return Err(EpdError::InvalidArchitectureBlock);
  }
 }
 Ok(())
}

fn put16(b:&mut[u8],o:usize,v:u16){b[o..o+2].copy_from_slice(&v.to_le_bytes());}
fn put32(b:&mut[u8],o:usize,v:u32){b[o..o+4].copy_from_slice(&v.to_le_bytes());}
fn put64(b:&mut[u8],o:usize,v:u64){b[o..o+8].copy_from_slice(&v.to_le_bytes());}

#[cfg(test)]
mod tests{
 use super::*;
 const fn arch()->[u8;128]{let mut a=[0u8;128];a[0]=1;a[74]=1;a}\n const ARCH:[u8;128]=arch();
 fn sample<'a>(ids:&'a[u64])->EntryProfileDescriptor<'a>{EntryProfileDescriptor{
  instance_id:22,architecture_id:1,architecture_binding_revision:1,
  entry_profile_id:0x0001_0001,entry_profile_major:1,entry_profile_minor:0,
  execution_mode:1,privilege_level:0,security_state:1,endianness:1,address_width_bits:48,
  translation_state:2,translation_regime_id:1,interrupt_state:1,exception_state:1,
  cache_state:1,coherency_state:1,fp_state:1,vector_state:1,root_address_space_id:3,
  root_pointer:0xffff_8000_0010_0000,entry_address_space_id:3,
  entry_address:0xffff_8000_0020_0000,stack_address_space_id:3,stack_usage_policy:1,
  stack_pointer:0xffff_8000_0030_4000,stack_base:0xffff_8000_0030_0000,
  stack_length:0x4000,stack_resource_id:0x101,translation_root_address_space_id:1,
  translation_granule_id:1,translation_root_address:0x1000,translation_root_resource_id:0x200,
  translation_resources:ids,architecture_state:&ARCH,
 }}
 #[test]fn encodes_exact_fixed_and_translation_fields(){
  let ids=[0x200,0x201];let mut out=[0u8;320];let n=sample(&ids).encode(&mut out).unwrap();
  assert_eq!(n,304);assert_eq!(&out[..4],&2u32.to_le_bytes());
  assert_eq!(&out[140..144],&[2,0,8,0]);assert_eq!(&out[144..152],&288u64.to_le_bytes());
  assert_eq!(&out[152..156],&[1,0,128,0]);assert_eq!(&out[288..304],&[0x00,2,0,0,0,0,0,0,1,2,0,0,0,0,0,0]);
 }
 #[test]fn rejects_unsorted_or_missing_root_resource(){
  let ids=[0x201,0x200];assert_eq!(sample(&ids).encode(&mut[0;320]),Err(EpdError::InvalidTranslation));
  let ids=[0x201];assert_eq!(sample(&ids).encode(&mut[0;320]),Err(EpdError::InvalidTranslation));
 }
 #[test]fn rejects_stack_overflow_and_unaligned_pointer(){
  let ids=[0x200];let mut e=sample(&ids);e.stack_base=u64::MAX-0xfff;e.stack_length=0x2000;
  assert_eq!(e.encode(&mut[0;320]),Err(EpdError::InvalidStack));
  e=sample(&ids);e.stack_pointer-=1;
  assert_eq!(e.encode(&mut[0;320]),Err(EpdError::InvalidStack));
 }
}
