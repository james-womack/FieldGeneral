//! The frozen forecast between refreshes (12.12).
use rules::command::{Handle, PlayerId};
use view::{Entry, Forecast};

fn entry(actor: u32, owner: u8, remaining: u32, speed: u32) -> Entry {
    Entry {
        actor: Handle(actor),
        owner: PlayerId(owner),
        remaining,
        speed,
    }
}

#[test]
fn a_new_entry_takes_its_place_and_moves_no_other() {
    let start = [entry(0, 0, 0, 100), entry(1, 0, 6, 100), entry(2, 0, 6, 80)];
    let mut forecast = Forecast {
        entries: start.to_vec(),
        frozen: vec![],
        ticks_left: None,
    };
    forecast.insert(entry(3, 1, 6, 100));
    let order: Vec<u32> = forecast.entries.iter().map(|entry| entry.actor.0).collect();
    assert_eq!(order, [0, 1, 3, 2]);
    // The enemy splits the two that would otherwise act together.
    assert_eq!(forecast.stacks().count(), 4);
    forecast.remove(Handle(3));
    assert_eq!(forecast.entries, start);
    assert_eq!(forecast.stacks().count(), 2);
}
