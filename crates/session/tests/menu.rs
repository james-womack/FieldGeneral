//! The menu of a match on one device, and the two orders in it.
use maps::crossroads;
use rules::command::{Command, GroupOrder, Order, PlayerId};
use session::{Session, skirmish};
use view::message::{Color, FromDevice, Person, ToDevice};

/// A match on one device, with its first player at the screen.
fn begun() -> (Session, PlayerId) {
    let person = |name: &str, color| Person {
        name: name.into(),
        color,
    };
    let lobby = skirmish::Lobby {
        players: vec![person("One", Color::Blue), person("Two", Color::Red)],
        timer: None,
        tick_limit: None,
        money: 800,
        devices: vec![vec![PlayerId(0), PlayerId(1)]],
    };
    let mut session = Session::start(skirmish::start(&crossroads(), lobby).unwrap()).unwrap();
    session.connect(0);
    let player = be_ready(&mut session);
    (session, player)
}

/// Whoever is asked for says that they are ready.
fn be_ready(session: &mut Session) -> PlayerId {
    let covers = session.take().into_iter().filter_map(|(_, it)| match it {
        ToDevice::Cover { next } => next,
        _ => None,
    });
    let player = { covers }.next_back().expect("somebody is asked for");
    session.receive(0, &FromDevice::Ready(player));
    player
}

fn say(session: &mut Session, player: PlayerId, order: Order<rules::command::Handle>) {
    let number = session.state().next_command(player);
    session.receive(
        0,
        &FromDevice::Order(Command {
            player,
            number,
            order,
        }),
    );
}

fn end_turn(session: &Session) -> Order<rules::command::Handle> {
    let (_, group) = session.state().open_group().unwrap();
    let order = GroupOrder::End;
    Order::InGroup { group, order }
}

#[test]
fn a_draw_can_be_offered_in_the_menu() {
    let (mut session, player) = begun();
    session.receive(0, &FromDevice::Menu(true));
    let before = session.state().next_command(player);
    say(&mut session, player, Order::OfferDraw);
    assert_eq!(session.state().next_command(player), before + 1);
    session.receive(0, &FromDevice::Menu(false));
    assert_eq!(be_ready(&mut session), player);
}

#[test]
fn a_player_can_surrender_in_the_menu() {
    let (mut session, player) = begun();
    session.receive(0, &FromDevice::Menu(true));
    say(&mut session, player, Order::Surrender);
    session.receive(0, &FromDevice::Menu(false));
    be_ready(&mut session);
    let end = end_turn(&session);
    say(&mut session, player, end);
    assert!(session.state().outcome().is_some());
}

#[test]
fn the_menu_takes_no_other_order_and_nobody_elses() {
    let (mut session, player) = begun();
    let other = PlayerId(1 - player.0);
    session.receive(0, &FromDevice::Menu(true));
    let before = session.state().open_group();
    say(&mut session, other, Order::Surrender);
    let end = end_turn(&session);
    say(&mut session, player, end);
    assert_eq!(session.state().open_group(), before);
    assert!(session.state().outcome().is_none());
    assert!(session.state().may_offer_draw(other));
}
