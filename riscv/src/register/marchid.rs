//! marchid register

read_only_csr! {
    /// `marchid` register
    Marchid: 0xF12,
    mask: usize::MAX,
    sentinel: 0,
}
