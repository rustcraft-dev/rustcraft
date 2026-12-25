//! The thread that talks to Discord: it keeps the status wanted, reaches Discord when it is not
//! reached yet (now and then, never in a loop), and tells it the status each time it changes.
#![cfg_attr(
    any(target_arch = "wasm32", target_os = "android", target_os = "ios"),
    allow(dead_code)
)]

use std::time::{Duration, Instant};

use super::Activity;

/// How long the thread waits before it tries to reach Discord again.
pub(super) const RETRY: Duration = Duration::from_secs(60);

/// A way to reach Discord.
pub(super) trait Connector {
    type Link: Link;
    fn connect(&mut self) -> Option<Self::Link>;
}

/// Discord, reached.
pub(super) trait Link {
    /// Shows `activity`, or takes the status away with `None`. An error: Discord is gone.
    fn set(&mut self, activity: Option<&Activity>) -> std::io::Result<()>;
}

/// What the thread knows: the status wanted, and Discord when it is reached.
pub(super) struct Worker<C: Connector> {
    connector: C,
    link: Option<C::Link>,
    wanted: Option<Activity>,
    /// Whether Discord shows `wanted` already.
    shown: bool,
    /// When it may try to reach Discord again.
    next_try: Option<Instant>,
}

impl<C: Connector> Worker<C> {
    pub(super) fn new(connector: C) -> Self {
        Self {
            connector,
            link: None,
            wanted: None,
            shown: true,
            next_try: None,
        }
    }

    pub(super) fn want(&mut self, activity: Option<Activity>) {
        if activity != self.wanted {
            self.wanted = activity;
            self.shown = false;
        }
    }

    /// Has the next step tell the status again: a Discord that quit is only found out so.
    pub(super) fn tell_again(&mut self) {
        self.shown = false;
    }

    /// Does what is due at `now`.
    pub(super) fn step(&mut self, now: Instant) {
        if self.wanted.is_none() {
            // taken away, and Discord let go: nothing to keep a socket open for
            if let Some(mut link) = self.link.take() {
                if !self.shown {
                    let _ = link.set(None);
                }
            }
            self.shown = true;
            return;
        }
        if self.link.is_none() {
            if self.next_try.is_some_and(|at| now < at) {
                return;
            }
            self.next_try = Some(now + RETRY);
            self.link = self.connector.connect();
            self.shown = false;
        }
        if let Some(link) = self.link.as_mut() {
            if !self.shown {
                match link.set(self.wanted.as_ref()) {
                    Ok(()) => self.shown = true,
                    Err(_) => {
                        self.link = None;
                        // at once, when it is due: Discord may have started again
                        self.step(now);
                    }
                }
            }
        }
    }
}

/// The game's side of the thread.
pub(super) struct Handle {
    to_thread: std::sync::mpsc::Sender<Option<Activity>>,
    /// What it was told, in the tests, where no thread starts.
    #[cfg(test)]
    from_game: std::sync::Mutex<std::sync::mpsc::Receiver<Option<Activity>>>,
}

impl Handle {
    pub(super) fn want(&self, activity: Option<Activity>) {
        let _ = self.to_thread.send(activity);
    }

    /// Everything it was told so far.
    #[cfg(test)]
    pub(super) fn told(&self) -> Vec<Option<Activity>> {
        self.from_game.lock().unwrap().try_iter().collect()
    }
}

/// Starts the thread. In the tests none starts: they never reach the Discord of the machine.
pub(super) fn start() -> Handle {
    let (to_thread, from_game) = std::sync::mpsc::channel();
    #[cfg(test)]
    return Handle {
        to_thread,
        from_game: std::sync::Mutex::new(from_game),
    };
    #[cfg(not(test))]
    {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            let spawned = std::thread::Builder::new()
                .name("discord presence".into())
                .spawn(move || run(Worker::new(super::ipc::Ipc::default()), from_game));
            if let Err(e) = spawned {
                bevy::log::warn!("cannot start the Discord status: {e}");
            }
        }
        #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
        drop(from_game);
        Handle { to_thread }
    }
}

/// The thread: takes in what the game wants, and does what is due, until the game is gone.
#[cfg(not(any(test, target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn run<C: Connector>(
    mut worker: Worker<C>,
    from_game: std::sync::mpsc::Receiver<Option<Activity>>,
) {
    use std::sync::mpsc::RecvTimeoutError;
    loop {
        match from_game.recv_timeout(RETRY) {
            Ok(activity) => {
                worker.want(activity);
                // only the last of a burst matters
                while let Ok(activity) = from_game.try_recv() {
                    worker.want(activity);
                }
            }
            Err(RecvTimeoutError::Timeout) => worker.tell_again(),
            Err(RecvTimeoutError::Disconnected) => {
                worker.want(None);
                worker.step(Instant::now());
                return;
            }
        }
        worker.step(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Discord {
        running: bool,
        tries: usize,
        shown: Vec<Option<Activity>>,
        /// Whether the next status breaks the link, as a Discord that quit.
        quits: bool,
    }

    #[derive(Clone, Default)]
    struct Fake(Rc<RefCell<Discord>>);

    struct FakeLink(Rc<RefCell<Discord>>);

    impl Connector for Fake {
        type Link = FakeLink;
        fn connect(&mut self) -> Option<FakeLink> {
            let mut discord = self.0.borrow_mut();
            discord.tries += 1;
            discord.running.then(|| FakeLink(self.0.clone()))
        }
    }

    impl Link for FakeLink {
        fn set(&mut self, activity: Option<&Activity>) -> std::io::Result<()> {
            let mut discord = self.0.borrow_mut();
            if std::mem::take(&mut discord.quits) {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            discord.shown.push(activity.cloned());
            Ok(())
        }
    }

    fn menus() -> Activity {
        Activity {
            details: "menus".into(),
            state: None,
        }
    }

    #[test]
    fn nothing_wanted_never_tries_to_reach_discord() {
        let discord = Fake::default();
        discord.0.borrow_mut().running = true;
        let mut worker = Worker::new(discord.clone());
        let start = Instant::now();
        worker.want(None);
        for second in 0..600 {
            worker.step(start + Duration::from_secs(second));
        }
        assert_eq!(discord.0.borrow().tries, 0);
    }

    #[test]
    fn a_discord_that_is_not_running_is_tried_again_only_after_a_while() {
        let discord = Fake::default();
        let mut worker = Worker::new(discord.clone());
        let start = Instant::now();
        worker.want(Some(menus()));
        for frame in 0..100 {
            worker.step(start + Duration::from_millis(frame));
        }
        assert_eq!(discord.0.borrow().tries, 1);
        // Discord opens: the next try reaches it, and shows the status once
        discord.0.borrow_mut().running = true;
        worker.step(start + RETRY);
        worker.step(start + RETRY * 2);
        let discord = discord.0.borrow();
        assert_eq!(discord.tries, 2);
        assert_eq!(discord.shown, vec![Some(menus())]);
    }

    #[test]
    fn a_change_is_shown_and_a_status_taken_away_lets_discord_go() {
        let discord = Fake::default();
        discord.0.borrow_mut().running = true;
        let mut worker = Worker::new(discord.clone());
        let now = Instant::now();
        worker.want(Some(menus()));
        worker.step(now);
        let solo = Activity {
            details: "solo".into(),
            state: None,
        };
        worker.want(Some(solo.clone()));
        worker.step(now);
        worker.want(None);
        worker.step(now);
        worker.step(now);
        assert_eq!(
            discord.0.borrow().shown,
            vec![Some(menus()), Some(solo), None]
        );
        assert!(worker.link.is_none());
    }

    #[test]
    fn a_discord_that_quits_is_reached_again_and_shown_the_status() {
        let discord = Fake::default();
        discord.0.borrow_mut().running = true;
        let mut worker = Worker::new(discord.clone());
        let now = Instant::now();
        worker.want(Some(menus()));
        worker.step(now);
        {
            let mut discord = discord.0.borrow_mut();
            (discord.running, discord.quits) = (false, true);
        }
        let solo = Activity {
            details: "solo".into(),
            state: None,
        };
        worker.want(Some(solo.clone()));
        worker.step(now);
        assert!(worker.link.is_none());
        discord.0.borrow_mut().running = true;
        worker.step(now + RETRY);
        assert_eq!(discord.0.borrow().shown.last(), Some(&Some(solo)));
    }

    #[test]
    fn a_discord_started_again_gets_the_status_though_nothing_changed() {
        let discord = Fake::default();
        discord.0.borrow_mut().running = true;
        let mut worker = Worker::new(discord.clone());
        let now = Instant::now();
        worker.want(Some(menus()));
        worker.step(now);
        // it quits and starts again meanwhile: the link is dead, and nothing shows
        *discord.0.borrow_mut() = Discord {
            running: true,
            quits: true,
            ..Discord::default()
        };
        worker.tell_again();
        worker.step(now + RETRY);
        assert_eq!(discord.0.borrow().shown, [Some(menus())]);
    }
}
