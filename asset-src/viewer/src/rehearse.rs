//! Tries the interactive viewer by itself: presses keys and buttons from inside the program and saves
//! what the window shows. No input device is involved.

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui_widgets::Activate,
};

use crate::Press;

#[derive(Resource)]
pub struct Plan {
    pub folder: String,
    /// Clip buttons to press one after another once driving and firing are done.
    pub clips: Vec<String>,
}

/// Seconds after which everything should have loaded, and the length of each step.
const START: f32 = 8.;
const STEP: f32 = 2.;

/// `done` counts half steps: first act, then take the picture.
pub fn act(
    mut commands: Commands,
    plan: Res<Plan>,
    time: Res<Time<Real>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    buttons: Query<(Entity, &Press)>,
    mut done: Local<usize>,
    mut leave: MessageWriter<AppExit>,
) {
    let (step, picture) = (*done / 2, *done % 2 == 1);
    let due = START + step as f32 * STEP + if picture { 0.7 } else { 0. };
    if time.elapsed_secs() < due {
        return;
    }
    *done += 1;
    if picture {
        let file = format!("{}/try-{step}.png", plan.folder);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(file));
        return;
    }
    keys.release_all();
    let held: &[KeyCode] = match step {
        1 => &[
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::ArrowLeft,
            KeyCode::ArrowUp,
        ],
        2 => &[KeyCode::Digit2, KeyCode::Space],
        _ => &[],
    };
    for key in held {
        keys.press(*key);
    }
    if step < 3 {
        return;
    }
    let Some(name) = plan.clips.get(step - 3) else {
        leave.write(AppExit::Success);
        return;
    };
    let mut found = buttons.iter();
    let found = found.find(|(_, it)| matches!(it, Press::Clip(clip) if clip == name));
    let (entity, _) = found.unwrap_or_else(|| panic!("no button for {name}"));
    commands.trigger(Activate { entity });
}
