//! A card under the header that walks a new player through the basics.
use crate::sim::Phase;
use crate::ui::*;
use crate::{Action, Screen, Session};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

struct Step {
    title: &'static str,
    body: &'static str,
    /// Steps the player completes by doing have no Next button.
    next: bool,
}

const fn read(title: &'static str, body: &'static str) -> Step {
    Step { title, body, next: true }
}

const fn act(title: &'static str, body: &'static str) -> Step {
    Step { title, body, next: false }
}

const STEPS: [Step; 8] = [
    read("Welcome, exile", "Enemies walk the road. Your Wardens stand beside it and attack on their own. Every enemy that gets through costs lives."),
    act("Open a map", "In the Maps tab, press Run on Tier 1. It is free and you can repeat it."),
    act("Place a Warden", "Tap a ringed spot next to the road (or press 1-9). Placing costs gold; tap the Warden again to take them back."),
    act("Start the wave", "Press Start wave (Space). Kills pay gold for more Wardens."),
    read("Loot and speed", "Items, gems and maps drop from enemies and are yours when the wave ends. Faster and Slower change the game speed."),
    act("Open the build", "Between waves, press Edit build to make the selected Warden stronger."),
    read("Grow the build", "Gear: equip drops. Skills: socket gems. Passives: spend points from level ups. Path: pick a specialisation. Esc goes back to the map."),
    read("You're ready", "Press Stats (Tab) on the map to see who does the damage. Higher tiers hit harder and drop better loot."),
];

/// Passes the steps the game shows as done.
pub(crate) fn advance(s: &mut Session) {
    let Some(mut step) = s.profile.tutorial else { return };
    let run = s.profile.run.as_ref();
    // Leaving the map before the first wave sends the lesson back to opening one.
    if run.is_none() && (2..=3).contains(&step) {
        step = 1;
    }
    loop {
        let done = match step {
            1 => run.is_some(),
            2 => run.is_some_and(|g| !g.wardens.is_empty()),
            3 => run.is_some_and(|g| g.wave > 0 || g.phase != Phase::Build),
            5 => matches!(s.screen, Screen::Gear | Screen::Gems | Screen::Tree | Screen::Spec),
            _ => false,
        };
        if !done {
            break;
        }
        step += 1;
    }
    s.profile.tutorial = Some(step);
}

pub(crate) fn card(ui: &mut ChildSpawnerCommands, s: &Session) {
    let Some(at) = s.profile.tutorial else { return };
    let Some(step) = STEPS.get(at as usize) else { return };
    let last = at as usize + 1 == STEPS.len();
    let mut node = Node { align_self: AlignSelf::Center, flex_direction: FlexDirection::Column, row_gap: px(4), width: px(680), max_width: percent(100), padding: px(10).all(), border: px(2).all(), border_radius: BorderRadius::all(px(8)), ..default() };
    // Each floating place is one the screen leaves empty: beside the spots, beside the tree, under the lists.
    match s.screen {
        Screen::Battle => (node.position_type, node.top, node.right, node.width) = (PositionType::Absolute, px(66), px(8), px(480)),
        Screen::Tree => (node.position_type, node.top, node.left, node.width) = (PositionType::Absolute, px(200), px(8), px(300)),
        Screen::Gear | Screen::Gems | Screen::Spec => (node.position_type, node.bottom, node.right, node.width) = (PositionType::Absolute, px(8), px(8), px(480)),
        _ => {}
    }
    // Hovered makes taps on the card stop here instead of reaching the map or tree under it.
    ui.spawn((node, Hovered::default(), BackgroundColor(PANEL), BorderColor::all(GOLD))).with_children(|c| {
        label(c, format!("Tutorial {}/{}: {}", at + 1, STEPS.len(), step.title), 16., GOLD);
        label(c, step.body, 14., Color::WHITE);
        row(c, |r| {
            if step.next {
                let to = (!last).then(|| at + 1);
                colored(r, if last { "Finish" } else { "Next" }, Action::Tutorial(to), GO);
            }
            if !last {
                button(r, "Skip tutorial", Action::Tutorial(None), false);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::Profile;

    #[test]
    fn steps_follow_what_the_player_does() {
        let mut s = Session { profile: Profile::new(7), screen: Screen::Maps, merc: 0, page: 0, slot: None, node: None, item: 0, zoom: 1, speed: 1, message: String::new(), dirty: false, stats: false, confirm: None, from_title: false, pending: 0., sounds: Vec::new(), banner: None, countdown: 0. };
        s.profile.tutorial = Some(1);
        advance(&mut s);
        assert_eq!(s.profile.tutorial, Some(1));
        s.profile.start_map(None);
        advance(&mut s);
        assert_eq!(s.profile.tutorial, Some(2));
        assert!(s.profile.place(0, 0));
        advance(&mut s);
        assert_eq!(s.profile.tutorial, Some(3));
        s.profile.leave_map();
        advance(&mut s);
        assert_eq!(s.profile.tutorial, Some(1));
    }

    #[test]
    fn older_saves_are_not_interrupted() {
        let mut p = Profile::new(7);
        p.tutorial = None;
        let save = p.save().replace(",\"tutorial\":null", "");
        assert!(!save.contains("tutorial"));
        assert_eq!(Profile::load(&save).unwrap().tutorial, None);
    }
}
