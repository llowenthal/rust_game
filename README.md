The game is in a currently working state. For now you can attack the goblins using the '1' key as a toggle to either attack or not. You can zero out the goblin's HP, but they don't die *yet.* I want this game to be something that can be picked up and beaten in ~4 hours with a heavy focus on playing on LAN. I would like to have up to 5 people in a server.

Multiplayer is working as the server/client architecture was built from nearly the beginning. Only two players can connect at the moment. I've tested it over LAN and it works fine. I haven't tested it over the internet yet, but I expect that as long as you have your ports forwarded you could connect over the internet.

How to run it:
- Terminal 1:
`cargo build --bin server`
- Terminal 2:
`CLIENT_ID=1 cargo run --bin my_game`
- Terminal 3:
`CLIENT_ID=2 cargo run --bin my_game`

Windows users:
1. Download/install RUSTUP-INIT.EXE (x64)
2. Download/install Gitbash/Git for Windows/x64 Setup
3. In gitbash/git run:
```
mkdir Projects
cd Projects
git clone https://github.com/llowenthal/rust_game.git
cd rust_game
cargo run --bin server
```

In a second gitbash/git terminal:
```
cd Projects/rust_game
CLIENT_ID=1 cargo run --bin my_game
```