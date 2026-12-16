//! CHP core-record semantic checks shared by the root validator.
use super::record::RecordView;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoreSemanticError {
    MissingRecord,
    InvalidRecordSize,
    InvalidArchitecture,
    InvalidEnum,
    InvalidIdentity,
    InvalidReference,
    InvalidCoverageSelection,
    InvalidReserved,
}

/// Validates the mandatory BCR and BPIR records and their BCR -> MRID reference.
/// The caller must first validate framing, uniqueness, core cardinality, and EPD.
pub fn validate_bcr_bpir(
    records: &[Option<RecordView<'_>>],
    architecture_id: u16,
) -> Result<(), CoreSemanticError> {
    let bcr = find(records, 1).ok_or(CoreSemanticError::MissingRecord)?;
    let bpir = find(records, 3).ok_or(CoreSemanticError::MissingRecord)?;
    let mrid = find(records, 4).ok_or(CoreSemanticError::MissingRecord)?;

    if bcr.record.len() < 88 || bpir.record.len() < 68 || mrid.record.len() < 64 {
        return Err(CoreSemanticError::InvalidRecordSize);
    }
    let b = bcr.record;
    if u16le(b,24) != architecture_id { return Err(CoreSemanticError::InvalidArchitecture); }
    let environment = u16le(b,26);
    if !(1..=3).contains(&environment) || !(1..=7).contains(&u16le(b,28)) {
        return Err(CoreSemanticError::InvalidEnum);
    }
    let source_state=u16le(b,30);
    if !(1..=3).contains(&source_state) { return Err(CoreSemanticError::InvalidEnum); }
    let source_registry=u32le(b,32);
    let source_id=u32le(b,36);
    let source_major=u16le(b,40);
    let source_minor=u16le(b,42);
    if source_state==1 {
        if source_registry==0 || source_id==0 || (source_major==0 && source_minor!=0) {
            return Err(CoreSemanticError::InvalidIdentity);
        }
    } else if source_registry!=0 || source_id!=0 || source_major!=0 || source_minor!=0 {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    let producer_class=u16le(b,44);
    let producer_state=u16le(b,46);
    if !(1..=8).contains(&producer_class) || !(1..=3).contains(&producer_state) {
        return Err(CoreSemanticError::InvalidEnum);
    }
    let producer_registry=u32le(b,48);
    let producer_id=u32le(b,52);
    let producer_revision=u32le(b,56);
    if producer_state==1 {
        if producer_registry==0 || producer_id==0 { return Err(CoreSemanticError::InvalidIdentity); }
    } else if producer_registry!=0 || producer_id!=0 || producer_revision!=0 {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    if u16le(b,60)>7 || u32le(b,80)!=0 || u32le(b,84)!=0 {
        return Err(CoreSemanticError::InvalidReserved);
    }
    let scope_mode=u16le(b,62);
    if !(1..=2).contains(&scope_mode) || u32le(b,64)!=mrid.instance_id {
        return Err(CoreSemanticError::InvalidReference);
    }
    let selection_count=u16le(b,68) as usize;
    let selection_entry_size=u16le(b,70) as usize;
    let selection_offset=u64le(b,72) as usize;
    let coverage_count=u16le(mrid.record,30) as usize;
    let coverage_size=u16le(mrid.record,28) as usize;
    let coverage_offset=u64le(mrid.record,32) as usize;
    if coverage_count==0 || coverage_count>4096 || coverage_size!=40 || coverage_offset!=64
        || coverage_offset.checked_add(coverage_count.checked_mul(coverage_size)
            .ok_or(CoreSemanticError::InvalidRecordSize)?) != Some(mrid.record.len()) {
        return Err(CoreSemanticError::InvalidRecordSize);
    }
    match scope_mode {
        1 => {
            if selection_count!=0 || selection_entry_size!=0 || selection_offset!=0 || b.len()!=88 {
                return Err(CoreSemanticError::InvalidCoverageSelection);
            }
        }
        2 => {
            if selection_count==0 || selection_count>4096 || selection_entry_size!=2
                || selection_offset<88 || selection_offset%2!=0 {
                return Err(CoreSemanticError::InvalidCoverageSelection);
            }
            let array_end=selection_offset.checked_add(selection_count.checked_mul(2)
                .ok_or(CoreSemanticError::InvalidCoverageSelection)?)
                .ok_or(CoreSemanticError::InvalidCoverageSelection)?;
            if array_end!=b.len() { return Err(CoreSemanticError::InvalidCoverageSelection); }
            if b[88..selection_offset].iter().any(|byte|*byte!=0) {
                return Err(CoreSemanticError::InvalidReserved);
            }
            let mut previous=None;
            for i in 0..selection_count {
                let index=u16le(b,selection_offset+i*2) as usize;
                if index>=coverage_count || previous.map_or(false,|p|index<=p) {
                    return Err(CoreSemanticError::InvalidCoverageSelection);
                }
                previous=Some(index);
            }
        }
        _=>unreachable!(),
    }

    let p=bpir.record;
    if u16le(p,24)!=architecture_id || u16le(p,42)!=0 || u32le(p,64)!=0 {
        return Err(CoreSemanticError::InvalidArchitecture);
    }
    let identifier_kind=u16le(p,26);
    let registry=u32le(p,28);
    let namespace=u32le(p,32);
    let namespace_version=u16le(p,36);
    let width=u16le(p,38);
    let scope=u16le(p,40);
    if registry!=1 || namespace_version!=1 || identifier_kind as u32!=namespace
        || !(1..=4).contains(&scope) || !matches!(width,32|64) {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    let expected_namespace=match architecture_id { 1=>1, 2=>2, 3=>3, _=>return Err(CoreSemanticError::InvalidArchitecture) };
    if namespace!=expected_namespace || width!=(if architecture_id==1 {32}else{64}) {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    let value=u64le(p,44);
    if width==32 && value>>32!=0 { return Err(CoreSemanticError::InvalidIdentity); }
    let scope_id=u64le(p,52);
    if (scope==1 && scope_id!=0) || (scope!=1 && scope_id==0) {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    if environment==2 && !matches!(scope,1|3) || environment==3 && !matches!(scope,2|4) {
        return Err(CoreSemanticError::InvalidIdentity);
    }
    // No processor-inventory record family is defined by baseline CHP 1.0.
    if u32le(p,60)!=0 { return Err(CoreSemanticError::InvalidReference); }
    Ok(())
}

fn find<'a>(records:&[Option<RecordView<'a>>],type_id:u32)->Option<RecordView<'a>> {
    records.iter().flatten().find(|record|record.type_id==type_id).copied()
}
fn u16le(b:&[u8],o:usize)->u16 { u16::from_le_bytes([b[o],b[o+1]]) }
fn u32le(b:&[u8],o:usize)->u32 { u32::from_le_bytes(b[o..o+4].try_into().unwrap()) }
fn u64le(b:&[u8],o:usize)->u64 { u64::from_le_bytes(b[o..o+8].try_into().unwrap()) }
