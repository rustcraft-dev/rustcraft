# Accounts

A rustcraft account is your name on the official server, on realms and on the servers that ask
for accounts, and it is what your friends find you by. You do not need one to play alone.

## When the game asks for one

The game opens on its menu and plays solo without an account. It asks for one only when something
needs it: joining the official server or another server, opening the friends, or changing your
skin. The account window then logs you in or creates the account, and carries on with what you
asked. To open it yourself, click the button of your name on the main menu.

Without an account you play as Player. Your solo worlds keep your inventory and position whether
you are logged in or not.

## The account window

- **Create account**: a username of 3 to 20 letters, digits or `_`, and a password of at least 10
  characters. The game then shows a **recovery code, once**. Write it down: it is the only way back
  into the account if you forget the password.
- **Log in** with them, on this computer or another. A session lasts 90 days after its last use.
- **Forgot password?**: your username, the recovery code and a new password. This ends the other
  sessions of the account and gives you a new recovery code.
- **Log out**, from the same window.

The rustcraft launcher has the same account: log in there and the game it starts is logged in too
([Install the game](./install.md)).

## On the web

[rustcraft.dev/account](https://rustcraft.dev/account) logs in with the same username and password,
or creates an account. It shows your name, your skin, your friends and your worlds in the cloud,
which you can download or delete there. Logging out there ends that session.

## Worlds in the cloud

A solo world can be kept in the cloud with your account, to carry on playing it on another computer
or on Android. Each world has its cloud off until you turn it on under Singleplayer; it is then sent
each time you leave it. The worlds of the cloud missing from the device are listed there to
download, and when a world changed on both sides the game asks which copy to keep. For now only
admins can turn it on.

## What the game may send

Two switches, on your account page and in the game (Settings, Data), say what the game sends to the
rustcraft hub to help improve it. Both are off until you turn them on.

- **Performance and crash data**: how fast the game runs, your hardware and settings, and the log of
  a crash.
- **Claude reports**: the story of each request to `/claude`, never your friends' messages nor the
  chat between players. They are kept 30 days.

## What the game and the hub keep

The game keeps your session in `account.ron` of the game folder ([Saves](./saves.md)), and asks the
hub for a certificate of your game, good for 7 days, that servers check without calling the hub;
it renews it in the background. A server that asks for accounts (`--auth hub`) takes you under your
account's name. A server that takes anyone (`--auth offline`) knows you by your account while you
are logged in, and as Player while you are not: there you are two players, each with its own
inventory and position.

The hub keeps your username, a hash of your password and of the recovery code, and when you signed
up or logged in, with no address (it counts sign-ups per address, but stores only a keyed hash).
Too many sign-ups or failed logins from one address in a short while are refused for a time.

How a server takes accounts (`--auth hub`) is in [Run a server](./run-a-server.md#accounts-on-a-server).
