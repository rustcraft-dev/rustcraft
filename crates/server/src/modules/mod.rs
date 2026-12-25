//! The server's feature modules (`ServerModule`): each holds the systems of one feature of the
//! game as sets (`FeatureSet`), gated by the official module of `shared::features` that turns it
//! on, and may handle the messages of its feature (`ClientToServerMessage::Feature`).
//!
//! `register_server_modules` registers them all at once when the server starts: their gates and
//! the routing of the feature messages (`FeatureMessageRouter`).

use std::sync::Arc;

use bevy::prelude::*;
use shared::features::{feature_enabled, ids};
use shared::messages::FeatureMessage;
use shared::ActiveFeatures;

use crate::network::dispatcher::FeatureSet;

/// A feature of the server: its systems, its gate and the messages it handles.
pub trait ServerModule: Send + Sync + 'static {
    /// The module's id, unique among the server's modules.
    fn id(&self) -> &'static str;
    /// The ids of the modules this one needs: it is off when one of them is.
    fn depends_on(&self) -> &'static [&'static str] {
        &[]
    }
    /// The official module that turns this one on (`shared::features::ids`); none for a module
    /// always on.
    fn feature(&self) -> Option<&'static str> {
        None
    }
    /// The sets of the systems the module holds (`FeatureSet`).
    fn sets(&self) -> &'static [FeatureSet] {
        &[]
    }
    /// Sets the module up in the server's app: its sets get the condition that its feature is
    /// on, those of a module always on are left as they are.
    fn build(&self, app: &mut App) {
        let Some(feature) = self.feature() else {
            return;
        };
        for set in self.sets() {
            app.configure_sets(FixedUpdate, set.clone().run_if(feature_enabled(feature)));
        }
    }
    /// Handles a message of a feature from the client `_client_id`: whether it was the module's.
    fn handle_feature_message(
        &self,
        _client_id: u64,
        _msg: &FeatureMessage,
        _world: &mut World,
    ) -> bool {
        false
    }
}

/// Declares an official module of the server that needs no other: its id, its official module
/// and its sets.
macro_rules! official_module {
    (
        $(#[$doc:meta])*
        $name:ident {
            id: $id:literal,
            feature: $feature:expr,
            sets: [$($set:ident),* $(,)?] $(,)?
        }
    ) => {
        $(#[$doc])*
        pub struct $name;

        impl ServerModule for $name {
            fn id(&self) -> &'static str {
                $id
            }
            fn feature(&self) -> Option<&'static str> {
                $feature
            }
            fn sets(&self) -> &'static [FeatureSet] {
                &[$(FeatureSet::$set),*]
            }
        }
    };
}

official_module! {
    /// Breath, burning, status effects and hunger.
    SurvivalModule {
        id: "survival",
        feature: Some(ids::SURVIVAL),
        sets: [Survival],
    }
}
official_module! {
    /// The wizard spells and the ether runes.
    SpellsModule {
        id: "spells",
        feature: Some(ids::MAGIC),
        sets: [Spells, Ether],
    }
}
official_module! {
    /// The boss.
    BossModule {
        id: "boss",
        feature: Some(ids::BOSSES),
        sets: [Boss],
    }
}
official_module! {
    /// The guardians of the descent.
    GuardiansModule {
        id: "guardians",
        feature: Some(ids::BOSSES),
        sets: [Guardians],
    }
}
official_module! {
    /// The villagers, their villages and the order boards.
    VillagesModule {
        id: "villages",
        feature: Some(ids::VILLAGES),
        sets: [Villages, Orders],
    }
}
official_module! {
    /// The portals.
    PortalsModule {
        id: "portals",
        feature: Some(ids::PORTALS),
        sets: [Portals],
    }
}
official_module! {
    /// The ziplines (the grapples, the ice axes and the rift pearls are moves, held by the
    /// rules: `ActiveFeatures::apply_module_gates_to_rules`).
    TraversalModule {
        id: "traversal",
        feature: Some(ids::TRAVERSAL),
        sets: [Ziplines],
    }
}
official_module! {
    /// The signals, the funnels and conveyors, and the TNT.
    EngineeringModule {
        id: "engineering",
        feature: Some(ids::ENGINEERING),
        sets: [Signal, Logistics, Tnt],
    }
}
official_module! {
    /// Teams, strikes, the boxes the blows are judged on, and the training dummies.
    CombatModule {
        id: "combat",
        feature: Some(ids::COMBAT),
        sets: [Combat],
    }
}

official_module! {
    /// The sealed rooms and their air, the air generators and the pumps
    /// (`crate::world::rooms`); breathing in the vacuum is the rule `vacuum`'s.
    SpaceLivingModule {
        id: "space_living",
        feature: Some(ids::SPACE_LIVING),
        sets: [Rooms],
    }
}

official_module! {
    /// The natural disasters an operator unleashes with `/disaster`.
    DisastersModule {
        id: "disasters",
        feature: Some(ids::DISASTERS),
        sets: [Disasters],
    }
}

/// Every official module of the server, each after the modules it needs.
pub fn official_modules() -> Vec<Arc<dyn ServerModule>> {
    vec![
        Arc::new(SurvivalModule),
        Arc::new(SpellsModule),
        Arc::new(BossModule),
        Arc::new(GuardiansModule),
        Arc::new(VillagesModule),
        Arc::new(PortalsModule),
        Arc::new(TraversalModule),
        Arc::new(EngineeringModule),
        Arc::new(CombatModule),
        Arc::new(DisastersModule),
        Arc::new(SpaceLivingModule),
        Arc::new(crate::photos::PhotosModule),
        Arc::new(crate::world_edit::WorldEditModule),
        Arc::new(crate::world::power::PowerModule),
        Arc::new(crate::vehicles::ships::ShipsModule),
        Arc::new(crate::world::stations::StationsModule),
        Arc::new(crate::world::track_laying::RailwaysModule),
        Arc::new(crate::agent::AgentModule),
    ]
}

/// Builds every official module in `app`: the gates of their sets. A condition on a set skips
/// its systems alone: the systems ordered before and after them still run, in their order.
pub fn build_official_modules(app: &mut App) {
    for module in official_modules() {
        module.build(app);
    }
}

/// Registers the official modules in the server's app: builds them, and keeps the routing of
/// their messages (`FeatureMessageRouter`).
pub fn register_server_modules(app: &mut App) {
    build_official_modules(app);
    app.insert_resource(FeatureMessageRouter::new(official_modules()));
}

/// Whether `module` is on with `features` (everything when there are none): its official module
/// is, and so are the modules of `modules` it needs. A module it needs and that is not in
/// `modules` turns it off.
fn module_enabled(
    modules: &[Arc<dyn ServerModule>],
    module: &dyn ServerModule,
    features: Option<&ActiveFeatures>,
) -> bool {
    let feature_on = module
        .feature()
        .is_none_or(|id| features.is_none_or(|features| features.is_enabled(id)));
    feature_on
        && module.depends_on().iter().all(|dep| {
            modules
                .iter()
                .find(|other| other.id() == *dep)
                .is_some_and(|other| module_enabled(modules, other.as_ref(), features))
        })
}

/// Hands each message of a feature from a client (`ClientToServerMessage::Feature`) to the
/// modules on, in their order, until one handles it.
#[derive(Resource, Clone, Default)]
pub struct FeatureMessageRouter {
    modules: Vec<Arc<dyn ServerModule>>,
}

impl FeatureMessageRouter {
    pub fn new(modules: Vec<Arc<dyn ServerModule>>) -> Self {
        Self { modules }
    }

    /// Routes `msg` from `client_id` to the modules of the world's router that are on with its
    /// `ActiveFeatures` (everything when it keeps none): whether one handled it. A message no
    /// module on handles is dropped.
    pub fn route(world: &mut World, client_id: u64, msg: &FeatureMessage) -> bool {
        let Some(modules) = world
            .get_resource::<FeatureMessageRouter>()
            .map(|router| router.modules.clone())
        else {
            debug!(
                "Dropping the {} message of client {client_id}: no feature module is registered",
                msg.feature
            );
            return false;
        };
        for module in &modules {
            let enabled = module_enabled(
                &modules,
                module.as_ref(),
                world.get_resource::<ActiveFeatures>(),
            );
            if enabled && module.handle_feature_message(client_id, msg, world) {
                return true;
            }
        }
        debug!(
            "Dropping the {} message (version {}) of client {client_id}: no module on handles it",
            msg.feature, msg.version
        );
        false
    }
}

/// Routes `msg` from `client_id` once the commands apply, with the whole world at hand
/// (`FeatureMessageRouter::route`).
pub fn queue_feature_message(commands: &mut Commands, client_id: u64, msg: FeatureMessage) {
    commands.queue(move |world: &mut World| {
        FeatureMessageRouter::route(world, client_id, &msg);
    });
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use shared::messages::ClientToServerMessage;

    use super::*;

    fn core_only() -> ActiveFeatures {
        ActiveFeatures {
            enabled_modules: [ids::CORE.to_string()].into(),
            enabled_packs: Vec::new(),
            ..ActiveFeatures::all_default()
        }
    }

    #[test]
    fn the_official_modules_are_told_apart_and_need_what_exists() {
        let modules = official_modules();
        let ids: std::collections::HashSet<&str> =
            modules.iter().map(|module| module.id()).collect();
        assert_eq!(ids.len(), modules.len(), "two modules share an id");
        for module in &modules {
            if let Some(feature) = module.feature() {
                assert!(
                    shared::features::OFFICIAL_MODULES.contains(&feature),
                    "{}",
                    module.id()
                );
            }
            for dep in module.depends_on() {
                assert!(ids.contains(dep), "{} needs {dep}", module.id());
            }
        }
    }

    /// The modules each call of `handle_feature_message` reached, with its client.
    #[derive(Resource, Default)]
    struct Calls(Vec<(&'static str, u64)>);

    /// A module that handles the messages of the feature named as its id.
    struct Recorder {
        id: &'static str,
        feature: Option<&'static str>,
        depends_on: &'static [&'static str],
    }

    impl ServerModule for Recorder {
        fn id(&self) -> &'static str {
            self.id
        }
        fn depends_on(&self) -> &'static [&'static str] {
            self.depends_on
        }
        fn feature(&self) -> Option<&'static str> {
            self.feature
        }
        fn handle_feature_message(
            &self,
            client_id: u64,
            msg: &FeatureMessage,
            world: &mut World,
        ) -> bool {
            world
                .get_resource_or_insert_with(Calls::default)
                .0
                .push((self.id, client_id));
            msg.feature == self.id
        }
    }

    fn message(feature: &str) -> FeatureMessage {
        FeatureMessage {
            feature: feature.to_string(),
            version: 1,
            payload: vec![1, 2, 3],
        }
    }

    /// A world whose router has a magic module, a survival module and a module needing the
    /// magic one, with `features`.
    fn routed_world(features: Option<ActiveFeatures>) -> World {
        let mut world = World::new();
        world.insert_resource(FeatureMessageRouter::new(vec![
            Arc::new(Recorder {
                id: "magic",
                feature: Some(ids::MAGIC),
                depends_on: &[],
            }),
            Arc::new(Recorder {
                id: "survival",
                feature: Some(ids::SURVIVAL),
                depends_on: &[],
            }),
            Arc::new(Recorder {
                id: "runes",
                feature: None,
                depends_on: &["magic"],
            }),
        ]));
        world.init_resource::<Calls>();
        if let Some(features) = features {
            world.insert_resource(features);
        }
        world
    }

    /// Sends `msg` as a client does, through the wire, and routes it as the dispatcher does.
    fn send(world: &mut World, client_id: u64, msg: FeatureMessage) {
        let wire = shared::game_message_to_payload(ClientToServerMessage::Feature(msg));
        let ClientToServerMessage::Feature(msg) =
            shared::payload_to_game_message::<ClientToServerMessage>(&wire).unwrap()
        else {
            panic!("a feature message");
        };
        world
            .run_system_once(move |mut commands: Commands| {
                queue_feature_message(&mut commands, client_id, msg.clone());
            })
            .unwrap();
    }

    fn calls(world: &mut World) -> Vec<(&'static str, u64)> {
        std::mem::take(&mut world.resource_mut::<Calls>().0)
    }

    #[test]
    fn a_feature_message_goes_to_the_module_that_handles_it() {
        for features in [Some(ActiveFeatures::all_default()), None] {
            let mut world = routed_world(features);
            send(&mut world, 7, message("survival"));
            // the modules before it are asked first, those after it not at all
            assert_eq!(calls(&mut world), [("magic", 7), ("survival", 7)]);
            send(&mut world, 8, message("runes"));
            assert_eq!(
                calls(&mut world),
                [("magic", 8), ("survival", 8), ("runes", 8)]
            );
            // a message no module handles is asked of each, and dropped
            send(&mut world, 9, message("nobody"));
            assert_eq!(calls(&mut world).len(), 3);
        }
    }

    #[test]
    fn a_feature_message_never_reaches_a_module_off() {
        let mut without_magic = ActiveFeatures::all_default();
        without_magic.enabled_modules.remove(ids::MAGIC);
        let mut world = routed_world(Some(without_magic));
        send(&mut world, 7, message("magic"));
        // neither the magic module nor the one needing it is asked
        assert_eq!(calls(&mut world), [("survival", 7)]);
        send(&mut world, 7, message("runes"));
        assert_eq!(calls(&mut world), [("survival", 7)]);
        send(&mut world, 7, message("survival"));
        assert_eq!(calls(&mut world), [("survival", 7)]);

        let mut world = routed_world(Some(core_only()));
        send(&mut world, 7, message("survival"));
        assert!(calls(&mut world).is_empty());

        // the features of the world are read when the message comes
        world.insert_resource(ActiveFeatures::all_default());
        send(&mut world, 7, message("survival"));
        assert_eq!(calls(&mut world), [("magic", 7), ("survival", 7)]);
    }

    #[test]
    fn a_feature_message_without_a_router_is_dropped() {
        let mut world = World::new();
        assert!(!FeatureMessageRouter::route(
            &mut world,
            7,
            &message("magic")
        ));
    }
}
