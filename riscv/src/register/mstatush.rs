//! mstatush register (RISCV-32 only)

pub use super::mstatus::{Endianness, GVA, MPV};

read_write_csr! {
    /// mstatush register
    Mstatush: 0x310,
    mask: 0xf0,
}

read_write_csr_field! {
    Mstatush,
    /// S-mode non-instruction-fetch memory endianness
    sbe,
    Endianness: [4:4],
}

read_write_csr_field! {
    Mstatush,
    /// M-mode non-instruction-fetch memory endianness
    mbe,
    Endianness: [5:5],
}

#[cfg(target_arch = "riscv32")]
read_only_csr_field! {
    Mstatush,
    /// Guest Virtual Address
    gva,
    GVA: [6:6]
}

#[cfg(target_arch = "riscv32")]
read_only_csr_field! {
    Mstatush,
    /// Machine Previous Virtualization
    mpv,
    MPV: [7:7]
}

set_rv32!(0x310);
clear_rv32!(0x310);

/// Set S-mode non-instruction-fetch memory endianness
#[inline]
pub unsafe fn set_sbe(endianness: Endianness) {
    match endianness {
        Endianness::BigEndian => _set(1 << 4),
        Endianness::LittleEndian => _clear(1 << 4),
    }
}

/// Set M-mode non-instruction-fetch memory endianness
#[inline]
pub unsafe fn set_mbe(endianness: Endianness) {
    match endianness {
        Endianness::BigEndian => _set(1 << 5),
        Endianness::LittleEndian => _clear(1 << 5),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mstatush() {
        let mut m = Mstatush::from_bits(0);

        [Endianness::LittleEndian, Endianness::BigEndian]
            .into_iter()
            .for_each(|endianness| {
                test_csr_field!(m, sbe: endianness);
                test_csr_field!(m, mbe: endianness);
            });

        // the RV32-only GVA (bit 6) and MPV (bit 7) fields must not be masked out
        assert_eq!(Mstatush::from_bits(0xc0).bits(), 0xc0);
    }
}
