/// How often the window reloads lists from the local databases.
pub(crate) const REFRESH_SECS: u64 = 3;
pub(crate) const PREVIEW_TEXT_CHARS: usize = 2000;
pub(crate) const DOWNLOADS_DIR: &str = "Downloads";
/// Bootstrap peers compiled into the app ("/ip4/<IP>/tcp/<port>/p2p/<PeerId>").
/// Empty: the node is the first one in the network or reaches doctors from its contacts.
pub(crate) const BOOTSTRAP_LIST: &[&str] = &[];
