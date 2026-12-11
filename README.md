# pico-todo

A tiny to-do list for your terminal, written in Rust. Tasks live in a single
text file at `~/.pico-todo.txt`, so there is no database, no server and
nothing to configure.

## Install

```sh
cargo install --path .
```

## Usage

```sh
pico-todo add "buy pierogi"   # add a task
pico-todo list                # show all tasks
pico-todo done 1              # mark task 1 as done
pico-todo rm 2                # remove task 2
```

Set `PICO_TODO_FILE` to store the list somewhere else (handy for tests or a
synced folder).

## Development

```sh
cargo test    # unit tests
cargo clippy  # lints
```

## License

MIT
