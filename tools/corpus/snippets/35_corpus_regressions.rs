// Step 10 corpus regressions: constructs the widened real
// corpus (serde_derive / ryu) exercised that snippets had
// not. Each fn isolates one shape so a body-parse fallback
// is visible per construct in the dump.
pub fn match_inner_attr(ty: i32) -> i32 {
    match ty {
        #![cfg_attr(all(test, exhaustive), deny(non_exhaustive_omitted_patterns))]
        0 => 1,
        _ => 2,
    }
}

pub fn or_pattern_let(buffer: &[u8], i: usize) -> bool {
    if let Some(b'e') | Some(b'E') = buffer.get(i) {
        return true;
    }
    false
}

pub fn compound_assign_if(mut e10: i32, dot_index: usize, e_index: usize) -> i32 {
    e10 -= if dot_index < e_index {
        (e_index - dot_index - 1) as i32
    } else {
        0
    };
    e10
}

pub fn if_method_chain(ieee_e2: u32, e2: i32) -> i32 {
    let shift = if ieee_e2 == 0 { 1 } else { ieee_e2 as i32 }
        .wrapping_sub(e2)
        .wrapping_sub(1023);
    shift
}

pub fn bitand_assign_compare(mut trailing: bool, m2: u64, shift: i32) -> bool {
    trailing &= (m2 & ((1_u64 << (shift - 1)) - 1)) == 0;
    trailing
}

pub fn uninit_decls(flag: bool) -> i32 {
    let e2: i32;
    let m2: u64;
    if flag {
        e2 = 1;
        m2 = 2;
    } else {
        e2 = 3;
        m2 = 4;
    }
    e2 + m2 as i32
}

pub fn unsafe_deref_compare(buffer: &[u8]) -> bool {
    if unsafe { *buffer.get_unchecked(0) } == b'-' {
        return true;
    }
    false
}

pub fn cast_shift_or(signed_m: bool, ieee_e2: u32, ieee_m2: u64) -> u64 {
    let ieee = ((((signed_m as u64) << 11) | ieee_e2 as u64) << 52) | ieee_m2;
    ieee
}
