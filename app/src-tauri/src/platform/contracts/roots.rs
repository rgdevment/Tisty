/// What this system says of the root certificates that name a server.
pub trait Roots {
    /// Whether it takes each one in only the first time something needs it, so those it keeps are not all it trusts.
    const FILLS: bool;

    /// The ones the person or whoever runs this machine said no to, or keeps for something other than naming a server.
    fn turned_down(&self) -> Vec<Vec<u8>>;
}
