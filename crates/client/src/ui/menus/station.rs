//! The screen that founds an orbital station (`docs/rfcs/orbital-stations.md`), opened by a right
//! click on an orbital core: the name of the station, the three orbits with the figures of each
//! (`Solar::orbit_figures`), and Found, which sends `StationMsg::Found`. Where no station can be
//! founded on the orbit chosen, it says why and Found stays disabled; the server judges again.

use bevy::{input_focus::InputFocus, prelude::*, text::EditableText};
use bevy_renet::RenetClient;
use shared::features::FeatureCodec;
use shared::messages::ClientToServerMessage;
use shared::world::solar::station::{
    OrbitFigures, Refusal, StationMsg, ThreadRefusal, MAX_STATION_NAME, STATION_FEATURE,
};
use shared::world::solar::OrbitKind;
use shared::TICKS_PER_SECOND;

use crate::i18n::{tr, trf};
use crate::network::{IncomingFeatureMessage, SendGameMessageExtension};
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::UiDialog;
use crate::ui::theme;
use crate::ui::widgets::button::ButtonVariant;
use crate::ui::widgets::dialog::{
    apply_form_check, close_dialog, spawn_form_dialog, CloseRequest, Dialog, DialogSubmit,
    FormChanged,
};
use crate::ui::widgets::hints::Hint;
use crate::ui::widgets::segmented::{spawn_segmented, SegmentChange, Segmented};
use crate::ui::widgets::text_field::{set_text, spawn_text_field, value_of, TextField};
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::solar::SolarClock;
use crate::world::ClientWorldMap;

/// The core whose screen to open, at the next frame.
#[derive(Resource, Default, Debug)]
pub struct StationScreen {
    asked: Option<IVec3>,
}

impl StationScreen {
    /// Opens the screen that founds a station around the core at `core`.
    pub fn ask(&mut self, core: IVec3) {
        self.asked = Some(core);
    }
}

/// The root of the open screen: the core, the field of the name, the orbit chosen, what each
/// orbit gives, and the line that says why the one chosen is refused.
#[derive(Component)]
pub struct StationForm {
    core: IVec3,
    input: Entity,
    kind: OrbitKind,
    figures: [Result<OrbitFigures, Refusal>; 3],
    refusal: Entity,
}

impl StationForm {
    fn chosen(&self) -> &Result<OrbitFigures, Refusal> {
        &self.figures[OrbitKind::ALL
            .iter()
            .position(|&kind| kind == self.kind)
            .unwrap_or(0)]
    }
}

/// The line under the orbits that says why the orbit chosen is refused.
#[derive(Component)]
pub struct StationRefusal;

const HINTS: [Hint; 3] = [
    Hint {
        keys: "Tab",
        action: "Move",
    },
    Hint {
        keys: "Enter",
        action: "Select",
    },
    Hint {
        keys: "Esc",
        action: "Cancel",
    },
];

pub fn station_plugin(app: &mut App) {
    app.init_resource::<StationScreen>()
        .add_systems(
            Update,
            (open_screen, receive).run_if(in_state(GameState::Game)),
        )
        .add_systems(
            OnExit(GameState::Game),
            |mut screen: ResMut<StationScreen>| {
                screen.asked = None;
            },
        );
}

/// The lang key of the name of `kind`.
fn orbit_key(kind: OrbitKind) -> &'static str {
    match kind {
        OrbitKind::Low => "station.orbit.low",
        OrbitKind::Polar => "station.orbit.polar",
        OrbitKind::Fixed => "station.orbit.fixed",
    }
}

/// The lang key of what `refusal` says to the player.
pub fn refusal_key(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NoSystem => "station.refused.no_system",
        Refusal::NotInOpenSpace => "station.refused.not_in_open_space",
        Refusal::TooLow => "station.refused.too_low",
        Refusal::TooHigh => "station.refused.too_high",
        Refusal::NoAlcove => "station.refused.no_alcove",
        Refusal::TooLarge => "station.refused.too_large",
    }
}

/// The lang key of what `refusal` of an anchor of a thread says to the player.
fn thread_refusal_key(refusal: ThreadRefusal) -> &'static str {
    match refusal {
        ThreadRefusal::NoSystem => "station.thread.refused.no_system",
        ThreadRefusal::NotInStation => "station.thread.refused.not_in_station",
        ThreadRefusal::NotFixed => "station.thread.refused.not_fixed",
        ThreadRefusal::NotOnEarth => "station.thread.refused.not_on_earth",
        ThreadRefusal::NoStationOver { nearest: None } => "station.thread.refused.no_station_over",
        ThreadRefusal::NoStationOver { nearest: Some(_) } => {
            "station.thread.refused.no_station_over_near"
        }
        ThreadRefusal::Roofed => "station.thread.refused.roofed",
        ThreadRefusal::Taken => "station.thread.refused.taken",
        ThreadRefusal::Unlinked => "station.thread.refused.unlinked",
        ThreadRefusal::NoThread => "station.thread.refused.no_thread",
    }
}

/// What `refusal` of an anchor of a thread says to the player: where the nearest fixed station
/// hangs, if it was named.
fn thread_refusal_text(refusal: ThreadRefusal) -> String {
    let key = thread_refusal_key(refusal);
    match refusal {
        ThreadRefusal::NoStationOver {
            nearest: Some(column),
        } => trf(
            key,
            &[("x", &column.x.to_string()), ("z", &column.y.to_string())],
        ),
        _ => tr(key).to_string(),
    }
}

/// What an orbit gives, in a line: its period, its speed, its share of shade.
fn figures_line(kind: OrbitKind, figures: &Result<OrbitFigures, Refusal>) -> String {
    let orbit = tr(orbit_key(kind));
    let Ok(figures) = figures else {
        return format!(
            "{orbit}: {}",
            tr(refusal_key(*figures.as_ref().unwrap_err()))
        );
    };
    let speed = format!("{:.0}", figures.speed);
    let shade = format!("{:.0}", figures.shade * 100.0);
    match figures.period {
        Some(period) => {
            let minutes = format!("{:.1}", period as f64 / TICKS_PER_SECOND as f64 / 60.0);
            trf(
                "station.figures",
                &[
                    ("orbit", &orbit),
                    ("minutes", &minutes),
                    ("speed", &speed),
                    ("shade", &shade),
                ],
            )
        }
        None => trf(
            "station.figures_still",
            &[("orbit", &orbit), ("speed", &speed), ("shade", &shade)],
        ),
    }
}

fn line(content: String, color: Color, font: &Handle<Font>) -> impl Bundle {
    (
        Text::new(content),
        crate::ui::fonts::reading_font(font, theme::font_s()),
        TextColor(color),
        Pickable::IGNORE,
    )
}

fn open_screen(
    mut screen: ResMut<StationScreen>,
    open: Query<(), With<StationForm>>,
    world_map: Res<ClientWorldMap>,
    clock: Res<SolarClock>,
    assets: Res<AssetServer>,
    focus: Res<InputFocus>,
    mut commands: Commands,
) {
    let Some(core) = screen.asked.take() else {
        return;
    };
    if !open.is_empty() {
        return;
    }
    let solar = world_map.blocks.solar();
    let at = core.as_vec3() + Vec3::splat(0.5);
    let figures = OrbitKind::ALL.map(|kind| match solar {
        Some(solar) => solar.orbit_figures(kind, at, clock.time),
        None => Err(Refusal::NoSystem),
    });
    // the first orbit a station can be founded on
    let kind = OrbitKind::ALL
        .into_iter()
        .zip(&figures)
        .find_map(|(kind, figures)| figures.is_ok().then_some(kind))
        .unwrap_or(OrbitKind::Low);
    let taken: Vec<&str> = solar.map_or_else(Vec::new, |solar| {
        solar.stations.iter().map(|s| s.name.as_str()).collect()
    });
    let name = (1..)
        .map(|number| format!("station-{number}"))
        .find(|name| !taken.contains(&name.as_str()))
        .unwrap_or_default();

    let font: Handle<Font> = assets.load(FONT_PATH);
    let field = spawn_text_field(
        &mut commands,
        &TextField {
            label: tr("station.name"),
            placeholder: "",
            max_characters: Some(MAX_STATION_NAME),
            font: font.clone(),
            font_size: theme::font_m(),
            reserve_error: false,
        },
    );
    commands
        .entity(field.input)
        .entry::<EditableText>()
        .and_modify(move |mut text| set_text(&mut text, &name));
    let dialog = Dialog {
        title: tr("station.title"),
        body: tr("station.help"),
        actions: &[
            (tr("common.cancel"), ButtonVariant::Default),
            (tr("station.found"), ButtonVariant::Primary),
        ],
        focused: 0,
    };
    let parts = spawn_form_dialog(
        &mut commands,
        &dialog,
        &[(tr("station.name"), field)],
        &HINTS,
        font.clone(),
        &focus,
    );
    let names = OrbitKind::ALL.map(|kind| tr(orbit_key(kind)));
    let orbits = spawn_segmented(
        &mut commands,
        &Segmented {
            label: tr("station.orbit"),
            options: &names,
            selected: OrbitKind::ALL.iter().position(|&k| k == kind).unwrap_or(0),
        },
        font.clone(),
    );
    let refusal = commands
        .spawn((StationRefusal, line(String::new(), theme::danger(), &font)))
        .id();
    if let Some(form) = parts.form {
        commands.spawn((
            line(tr("station.orbit").to_string(), theme::text(), &font),
            ChildOf(form),
        ));
        commands.entity(orbits).insert(ChildOf(form));
        for (kind, figures) in OrbitKind::ALL.into_iter().zip(&figures) {
            commands.spawn((
                line(figures_line(kind, figures), theme::muted(), &font),
                ChildOf(form),
            ));
        }
        commands.entity(refusal).insert(ChildOf(form));
    }
    commands.entity(orbits).observe(choose_orbit);
    commands
        .entity(parts.root)
        .insert((
            StationForm {
                core,
                input: field.input,
                kind,
                figures,
                refusal,
            },
            UiDialog,
            Visibility::Visible,
            DespawnOnExit(GameState::Game),
        ))
        .observe(check_form)
        .observe(found_on_submit);
}

/// Shows why the orbit chosen is refused, and lets Found be pressed only with a name and an
/// orbit a station can be founded on.
fn check(commands: &mut Commands, root: Entity, form: &StationForm, name: &str) {
    let refused = form.chosen().as_ref().err().copied();
    let said = refused.map_or_else(String::new, |refusal| tr(refusal_key(refusal)).to_string());
    commands.entity(form.refusal).insert(Text::new(said));
    let submittable = refused.is_none() && !name.trim().is_empty();
    apply_form_check(commands, root, vec![None], submittable);
}

fn check_form(changed: On<FormChanged>, forms: Query<&StationForm>, mut commands: Commands) {
    if let Ok(form) = forms.get(changed.entity) {
        let name = changed.values.first().map_or("", String::as_str);
        check(&mut commands, changed.entity, form, name);
    }
}

fn choose_orbit(
    change: On<SegmentChange>,
    parents: Query<&ChildOf>,
    mut forms: Query<(Entity, &mut StationForm)>,
    texts: Query<&EditableText>,
    mut commands: Commands,
) {
    let Some(kind) = OrbitKind::ALL.get(change.index).copied() else {
        return;
    };
    let Some(root) = parents
        .iter_ancestors(change.entity)
        .find(|&ancestor| forms.contains(ancestor))
    else {
        return;
    };
    let Ok((root, mut form)) = forms.get_mut(root) else {
        return;
    };
    form.kind = kind;
    let name = value_of(&texts, form.input);
    check(&mut commands, root, &form, &name);
}

/// Asks the server to found the station, then closes the screen. A screen already closing was
/// submitted before in this update.
fn found_on_submit(
    submit: On<DialogSubmit>,
    forms: Query<&StationForm, Without<CloseRequest>>,
    texts: Query<&EditableText>,
    client: Option<ResMut<RenetClient>>,
    mut commands: Commands,
) {
    let root = submit.entity;
    let Ok(form) = forms.get(root) else {
        return;
    };
    let msg = StationMsg::Found {
        core: form.core,
        name: value_of(&texts, form.input).trim().to_string(),
        kind: form.kind,
    };
    match (msg.encode(), client) {
        (Ok(msg), Some(mut client)) => {
            client.send_game_message(ClientToServerMessage::Feature(msg));
        }
        (Err(err), _) => error!("{err}"),
        (Ok(_), None) => {}
    }
    close_dialog(&mut commands, root, true);
}

/// What the server answers: the station founded, or why not.
fn receive(
    mut commands: Commands,
    mut news: MessageReader<IncomingFeatureMessage>,
    assets: Res<AssetServer>,
) {
    for IncomingFeatureMessage(msg) in news.read() {
        if msg.feature != STATION_FEATURE {
            continue;
        }
        let (said, kind) = match StationMsg::decode(msg) {
            Ok(StationMsg::Founded { name }) => {
                (trf("station.founded", &[("name", &name)]), ToastKind::Info)
            }
            Ok(StationMsg::Refused(refusal)) => {
                (tr(refusal_key(refusal)).to_string(), ToastKind::Error)
            }
            Ok(StationMsg::Anchored { name, linked }) => {
                let key = if linked {
                    "station.thread.linked"
                } else {
                    "station.thread.anchored"
                };
                (trf(key, &[("name", &name)]), ToastKind::Info)
            }
            Ok(StationMsg::ThreadRefused(refusal)) => {
                (thread_refusal_text(refusal), ToastKind::Error)
            }
            Ok(StationMsg::Found { .. }) => continue,
            Err(err) => {
                warn!("{err}");
                continue;
            }
        };
        show_toast(&mut commands, &said, kind, assets.load(FONT_PATH));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a refusal the server can send that the screen has no text for, which
    /// would show the bare key.
    #[test]
    fn every_refusal_and_orbit_has_a_text() {
        let refusals = [
            Refusal::NoSystem,
            Refusal::NotInOpenSpace,
            Refusal::TooLow,
            Refusal::TooHigh,
            Refusal::NoAlcove,
            Refusal::TooLarge,
        ];
        let keys = refusals
            .map(refusal_key)
            .into_iter()
            .chain(OrbitKind::ALL.map(orbit_key));
        for key in keys {
            assert!(crate::i18n::tr_known(key).is_some(), "{key} has no text");
        }
    }

    /// The bug caught: a refusal of an anchor, or a word of a thread, that has no text, which
    /// would show the bare key.
    #[test]
    fn every_refusal_and_word_of_a_thread_has_a_text() {
        let refusals = [
            ThreadRefusal::NoSystem,
            ThreadRefusal::NotInStation,
            ThreadRefusal::NotFixed,
            ThreadRefusal::NotOnEarth,
            ThreadRefusal::NoStationOver { nearest: None },
            ThreadRefusal::NoStationOver {
                nearest: Some(IVec2::new(3, -4)),
            },
            ThreadRefusal::Roofed,
            ThreadRefusal::Taken,
            ThreadRefusal::Unlinked,
            ThreadRefusal::NoThread,
        ];
        let keys = refusals
            .map(thread_refusal_key)
            .into_iter()
            .chain(["station.thread.anchored", "station.thread.linked"]);
        for key in keys {
            assert!(crate::i18n::tr_known(key).is_some(), "{key} has no text");
        }
    }
}
