#[path = "../../checks/banned.rs"]
mod banned;

fn main() {
    // RON reads the map files and serde is what RON is built on.
    banned::check_crate(&["ron", "rules", "serde"]);
}
