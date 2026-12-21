//! mimpid register

read_only_csr! {
    /// `mimpid` register
    Mimpid: 0xF13,
    mask: usize::MAX,
    sentinel: 0,
}
