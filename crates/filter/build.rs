#[path = "../../checks/banned.rs"]
mod banned;

fn main() {
    banned::check_crate(&["rules", "serde", "sim", "view"]);
}
