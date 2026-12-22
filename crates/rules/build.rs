#[path = "../../checks/banned.rs"]
mod banned;

fn main() {
    // RON reads the data files and serde is what RON is built on.
    banned::check_crate(&["ron", "serde"]);
}
