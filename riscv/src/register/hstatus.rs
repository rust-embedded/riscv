//! hstatus register

pub use super::misa::XLEN;
pub use super::mseccfg::PMM;
pub use super::mstatus::{Endianness, GVA};

use crate::bits::{bf_extract, bf_insert};

#[cfg(not(target_arch = "riscv32"))]
read_write_csr! {
    /// hstatus register
    Hstatus: 0x600,
    mask: 0x0003_0003_0073_F3E0,
}

#[cfg(target_arch = "riscv32")]
read_write_csr! {
    /// hstatus register
    Hstatus: 0x600,
    mask: 0x0073_F3E0,
}

csr_field_enum! {
    /// Supervisor Previous Virtualization Mode
    SPV {
        default: NoVirtualization,
        NoVirtualization = 0,
        Virtualization = 1,
    }
}

csr_field_enum! {
    /// Supervisor Previous Virtual Privilege
    SPVP {
        default: VirtualUser,
        VirtualUser = 0,
        VirtualSupervisor = 1,
    }
}

csr_field_enum! {
    /// Hypervisor User Mode Handling
    HU {
        default: HandlingOff,
        HandlingOff = 0,
        HandlingOn = 1,
    }
}

csr_field_enum! {
    /// Virtual Trap Virtual Memory
    VTVM {
        default: TrapMemoryDisabled,
        TrapMemoryDisabled = 0,
        TrapMemoryEnabled = 1,
    }
}

csr_field_enum! {
    /// Virtual Timeout Wait
    VTW {
        default: IndefiniteWFI,
        IndefiniteWFI = 0,
        TrapOnWFI = 1,
    }
}

csr_field_enum! {
    /// Virtual Trap SRET
    VTSR {
        default: TrapResumeInU,
        TrapResumeInU = 0,
        TrapCapturedInHS = 1,
    }
}

read_only_csr_field! {
    Hstatus,
    /// Guest Virtual Address
    gva,
    GVA: [6:6],
}

read_write_csr_field! {
    Hstatus,
    /// Supervisor Previous Virtualization
    spv,
    SPV: [7:7],
}

read_write_csr_field! {
    Hstatus,
    /// Supervisor Previous Virtual Privilege
    spvp,
    SPVP: [8:8],
}

read_write_csr_field! {
    Hstatus,
    /// Hypervisor User HLV HLVX HSV Enable
    hu,
    HU: [9:9],
}

read_write_csr_field! {
    Hstatus,
    /// Virtual Guest External Interrupt Number
    vgein: [12:17],
}

read_write_csr_field! {
    Hstatus,
    /// Virtual Trap Virtual Memory
    vtvm,
    VTVM: [20:20],
}

read_write_csr_field! {
    Hstatus,
    /// Virtual Timeout Wait
    vtw,
    VTW: [21:21],
}

read_write_csr_field! {
    Hstatus,
    /// Virtual Trap SRET
    vtsr,
    VTSR: [22:22],
}

#[cfg(not(target_arch = "riscv32"))]
read_write_csr_field! {
    Hstatus,
    /// Hypervisor User Pointer Masking Mode
    hupmm,
    PMM: [48:49],
}

impl Hstatus {
    /// Effective xlen in VS-mode (i.e., `VSXLEN`).
    ///
    /// In RISCV-32, VSXL does not exist, and `VSXLEN` is always [`XLEN::XLEN32`].
    #[inline]
    pub fn vsxl(&self) -> XLEN {
        match () {
            #[cfg(not(target_arch = "riscv32"))]
            () => XLEN::try_from(bf_extract(self.bits, 32, 2)).unwrap_or_default(),
            #[cfg(target_arch = "riscv32")]
            () => XLEN::XLEN32,
        }
    }

    /// Update Effective xlen in VS-mode (i.e., `VSXLEN`).
    ///
    /// Note this updates a previously read [`Hstatus`] value, but does not
    /// affect the hstatus CSR itself.
    ///
    /// # Note
    ///
    /// In RISCV-32, `VSXL` does not exist, and `VSXLEN` is always [`XLEN::XLEN32`].
    #[inline]
    #[cfg(not(target_arch = "riscv32"))]
    pub fn set_vsxl(&mut self, uxl: XLEN) {
        self.bits = bf_insert(self.bits, 32, 2, uxl as usize);
    }

    /// VS-mode non-instruction-fetch memory endianness.
    #[inline]
    pub fn vsbe(&self) -> Endianness {
        Endianness::from(bf_extract(self.bits, 5, 1) != 0)
    }

    /// Update VS-mode non-instruction-fetch memory endianness
    ///
    /// Note this updates a previously read [`Hstatus`] value, but does not
    /// affect the hstatus CSR itself. See [`set_vsbe`] to directly update the
    /// CSR.
    #[inline]
    pub fn set_vsbe(&mut self, endianness: Endianness) {
        self.bits = bf_insert(self.bits, 5, 1, endianness as usize);
    }
}

/// Bitfield constants for the `hstatus` fields that are implemented manually
/// (rather than via the field macros) because they only exist on 64-bit targets.
///
/// These complement the macro-generated `<FIELD>_SHIFT`/`_WIDTH`/`_MASK`
/// constants for the remaining `hstatus` fields.
/// HUPMM left unimplemented
#[cfg(not(target_arch = "riscv32"))]
impl Hstatus {
    /// Bit shift of the `vsxl` (VS-mode XLEN) field.
    pub const VSXL_SHIFT: usize = 32;
    /// Bit width of the `vsxl` field.
    pub const VSXL_WIDTH: usize = 2;
    /// Field-shifted bitmask of the `vsxl` field.
    pub const VSXL_MASK: usize = ((1 << Self::VSXL_WIDTH) - 1) << Self::VSXL_SHIFT;
}

set!(0x600);
clear!(0x600);

set_clear_csr!(
    /// Virtual Trap Virtual Memory
    , set_vtvm, clear_vtvm, 1 << 20);
set_clear_csr!(
    /// Virtual Timeout Wait
    , set_vtw, clear_vtw, 1 << 21);
set_clear_csr!(
    /// Virtual Trap SRET
    , set_vtsr, clear_vtsr, 1 << 22);

/// Set VS-mode non-instruction-fetch memory endianness
#[inline]
pub unsafe fn set_vsbe(endianness: Endianness) {
    match endianness {
        Endianness::BigEndian => _set(1 << 5),
        Endianness::LittleEndian => _clear(1 << 5),
    }
}

/// Supervisor Previous Virtualization Mode
#[inline]
pub unsafe fn set_spv(spv: SPV) {
    match spv {
        SPV::NoVirtualization => _set(1 << 7),
        SPV::Virtualization => _clear(1 << 7),
    }
}

/// Supervisor Previous Virtual Privilege
#[inline]
pub unsafe fn set_spvp(spvp: SPVP) {
    match spvp {
        SPVP::VirtualSupervisor => _set(1 << 8),
        SPVP::VirtualUser => _clear(1 << 8),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_hstatus() {
        #[cfg(not(target_arch = "riscv32"))]
        {
            let mut hstatus = Hstatus::from_bits(0);
            test_csr_field!(hstatus, hupmm: PMM::Disabled);
            test_csr_field!(hstatus, hupmm: PMM::EnabledXlen57);
            test_csr_field!(hstatus, hupmm: PMM::EnabledXlen48);
        }
        [VTSR::TrapResumeInU, VTSR::TrapCapturedInHS]
            .into_iter()
            .for_each(|vtsr| {
                let m = Hstatus::from_bits(vtsr.into_usize() << 22);
                assert_eq!(m.vtsr(), vtsr);
                assert_eq!(m.try_vtsr(), Ok(vtsr));
            });
        [VTW::IndefiniteWFI, VTW::TrapOnWFI]
            .into_iter()
            .for_each(|vtw| {
                let m = Hstatus::from_bits(vtw.into_usize() << 21);
                assert_eq!(m.vtw(), vtw);
                assert_eq!(m.try_vtw(), Ok(vtw));
            });
        [VTVM::TrapMemoryDisabled, VTVM::TrapMemoryEnabled]
            .into_iter()
            .for_each(|vtvm| {
                let m = Hstatus::from_bits(vtvm.into_usize() << 20);
                assert_eq!(m.vtvm(), vtvm);
                assert_eq!(m.try_vtvm(), Ok(vtvm));
            });
        [HU::HandlingOff, HU::HandlingOn]
            .into_iter()
            .for_each(|hu| {
                let m = Hstatus::from_bits(hu.into_usize() << 9);
                assert_eq!(m.hu(), hu);
                assert_eq!(m.try_hu(), Ok(hu));
            });
        [SPVP::VirtualSupervisor, SPVP::VirtualUser]
            .into_iter()
            .for_each(|spvp| {
                let m = Hstatus::from_bits(spvp.into_usize() << 8);
                assert_eq!(m.spvp(), spvp);
                assert_eq!(m.try_spvp(), Ok(spvp));
            });
        [SPV::NoVirtualization, SPV::Virtualization]
            .into_iter()
            .for_each(|spv| {
                let m = Hstatus::from_bits(spv.into_usize() << 7);
                assert_eq!(m.spv(), spv);
                assert_eq!(m.try_spv(), Ok(spv));
            });
        #[cfg(not(target_arch = "riscv32"))]
        {
            [XLEN::XLEN32, XLEN::XLEN64, XLEN::XLEN128]
                .into_iter()
                .for_each(|xlen| {
                    let mut h = Hstatus::from_bits(0);
                    h.set_vsxl(xlen);
                    assert_eq!(h.vsxl(), xlen);
                });

            [Endianness::LittleEndian, Endianness::BigEndian]
                .into_iter()
                .for_each(|endianness| {
                    let mut h = Hstatus::from_bits(0);
                    h.set_vsbe(endianness);
                    assert_eq!(h.vsbe(), endianness);
                });

            [GVA::NoTranslation, GVA::GuestAddress]
                .into_iter()
                .for_each(|gva| {
                    let m = Hstatus::from_bits(gva.into_usize() << 6);
                    assert_eq!(m.gva(), gva);
                    assert_eq!(m.try_gva(), Ok(gva));
                });
        }
    }
}
