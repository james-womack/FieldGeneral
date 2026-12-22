#[path = "../../checks/banned.rs"]
mod banned;

fn main() {
    banned::check_crate(&["blake3", "rules", "serde"]);
}
