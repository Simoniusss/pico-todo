# pico-todo

A tiny to-do list for your terminal, written in Rust. Tasks live in a single
text file at `~/.pico-todo.txt`, so there is no database, no server and
nothing to configure.

## Why it exists

Task apps want your attention: accounts, notifications, a subscription, the
cloud. pico-todo wants five seconds of it. It is for people who live in the
terminal and want their day's tasks in one plain file they fully own.

- **Zero config.** One command to add a task, one to see the list. Nothing to
  sign up for, nothing to set up.
- **Your data stays yours.** The whole "database" is one text file: easy to
  back up, sync with any file sync tool, or open in any editor.
- **Works offline, forever.** No server to shut down and take your list with
  it. The file will still be readable in twenty years.
- **Small on purpose.** One dependency-free binary, a few kilobytes. If a
  feature needs a settings file, it does not belong here.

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
