use bevy::prelude::*;
use bevy_renet::renet::{ClientId, RenetServer};
use shared::{
    features::FeatureCodec,
    get_customized_client_to_server_channels,
    messages::{ClientToServerMessage, ServerToClientMessage},
    utils::format_bytes,
    ChannelResolvableExt,
};

use crate::world::data::ServerWorldMap;

pub trait SendGameMessageExtension {
    fn send_game_message(&mut self, client_id: ClientId, message: ServerToClientMessage);
    /// Sends `message` in the envelope of the features (`wrapped`).
    fn send_feature(&mut self, client_id: ClientId, message: &impl FeatureCodec);
    fn broadcast_game_message(&mut self, message: ServerToClientMessage);
    fn receive_game_message(
        &mut self,
        client_id: ClientId,
    ) -> Option<Result<ClientToServerMessage, Box<bincode::ErrorKind>>>;
    fn receive_game_message_by_channel(
        &mut self,
        client_id: ClientId,
        channel: u8,
    ) -> Option<Result<ClientToServerMessage, Box<bincode::ErrorKind>>>;
}

/// Messages above this size are logged when sent: 10 KiB.
const LARGE_MESSAGE_SIZE: u64 = 10 * 1024;

impl SendGameMessageExtension for RenetServer {
    fn send_game_message(&mut self, client_id: ClientId, message: ServerToClientMessage) {
        // a bot has no connection: what is sent to a player reaches no one
        if crate::bots::is_bot(client_id) {
            return;
        }
        let channel = message.get_channel_id();
        let mob = crate::perf::is_mob_message(&message);
        let payload = shared::game_message_to_payload(message);
        let size = payload.len() as u64;
        if mob {
            crate::perf::count_mob_message(size, channel == shared::STC_SNAPSHOT_CHANNEL);
        }
        if size > LARGE_MESSAGE_SIZE {
            info!("Sending game message of size: {}", format_bytes(size));
        }
        self.send_message(client_id, channel, payload);
    }

    fn send_feature(&mut self, client_id: ClientId, message: &impl FeatureCodec) {
        if let Some(message) = wrapped(message) {
            self.send_game_message(client_id, message);
        }
    }

    fn broadcast_game_message(&mut self, message: ServerToClientMessage) {
        let channel = message.get_channel_id();
        let payload = shared::game_message_to_payload(message);
        let size = payload.len() as u64;
        if size > LARGE_MESSAGE_SIZE {
            info!("Broadcasting game message of size: {}", format_bytes(size));
        }
        self.broadcast_message(channel, payload);
    }

    fn receive_game_message_by_channel(
        &mut self,
        client_id: ClientId,
        channel: u8,
    ) -> Option<Result<ClientToServerMessage, Box<bincode::ErrorKind>>> {
        let payload = self.receive_message(client_id, channel)?;
        let message = shared::payload_to_game_message_limited::<ClientToServerMessage>(
            &payload,
            shared::MAX_CLIENT_MESSAGE_SIZE,
        );
        if let Err(err) = &message {
            debug!("Error deserializing message: {:?}", err);
        }
        Some(message)
    }

    fn receive_game_message(
        &mut self,
        client_id: ClientId,
    ) -> Option<Result<ClientToServerMessage, Box<bincode::ErrorKind>>> {
        get_customized_client_to_server_channels()
            .into_iter()
            .find_map(|channel| self.receive_game_message_by_channel(client_id, channel.channel_id))
    }
}

/// `message` in the envelope of the features; none, logged, if it cannot be encoded.
pub fn wrapped(message: &impl FeatureCodec) -> Option<ServerToClientMessage> {
    match message.encode() {
        Ok(message) => Some(ServerToClientMessage::Feature(message)),
        Err(err) => {
            error!("{err}");
            None
        }
    }
}

/// Sends `message` to every connected player in the world.
pub fn send_to_world(
    server: &mut RenetServer,
    world_map: &ServerWorldMap,
    message: ServerToClientMessage,
) {
    for client in server.clients_id() {
        if world_map.players.contains_key(&client) {
            server.send_game_message(client, message.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::log::tracing::{self, Event, Level, Subscriber};
    use bevy::log::tracing_subscriber::{
        layer::{Context, SubscriberExt},
        Layer, Registry,
    };
    use bevy_renet::renet::RenetClient;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    /// Counts the lines a server writes with its log at the level info, the default.
    struct Lines(Arc<AtomicUsize>);

    impl<S: Subscriber> Layer<S> for Lines {
        fn on_event(&self, event: &Event, _: Context<S>) {
            if *event.metadata().level() <= Level::INFO {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    #[test]
    fn a_client_whose_messages_cannot_be_read_does_not_fill_the_log() {
        let channel = shared::CTS_STANDARD_CHANNEL;
        let mut server = RenetServer::new(shared::get_shared_renet_config());
        let mut client = RenetClient::new(shared::get_shared_renet_config());
        client.set_connected();
        server.add_connection(1);
        for _ in 0..20 {
            client.send_message(channel, vec![0xFF; 16]);
        }
        for packet in client.get_packets_to_send() {
            server.process_packet_from(&packet, 1).unwrap();
        }

        let lines = Arc::new(AtomicUsize::new(0));
        let mut unread = 0;
        let log = Registry::default().with(Lines(lines.clone()));
        tracing::subscriber::with_default(log, || {
            while let Some(message) = server.receive_game_message_by_channel(1, channel) {
                assert!(message.is_err());
                unread += 1;
            }
        });
        assert!(unread > 1, "{unread} messages came");
        assert_eq!(lines.load(Ordering::Relaxed), 0);
    }
}
