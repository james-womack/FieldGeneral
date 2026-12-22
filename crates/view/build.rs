#[path = "../../checks/banned.rs"]
mod banned;

fn main() {
    // Without `sim` here, nothing that uses a view can reach the true state (13.4).
    banned::check_crate(&["rules", "serde"]);
}
