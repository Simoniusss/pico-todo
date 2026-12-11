use std::env;
use std::fmt;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
enum Command {
    Add(String),
    List,
    Done(usize),
    Remove(usize),
    Help,
}

#[derive(Debug, PartialEq)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn parse_args(args: &[String]) -> Result<Command, ParseError> {
    let cmd = match args.first().map(String::as_str) {
        None | Some("-h") | Some("--help") | Some("help") => Command::Help,
        Some("add") => {
            let text = args[1..].join(" ");
            if text.is_empty() {
                return Err(ParseError("add needs some text, e.g. `pico-todo add buy pierogi`".into()));
            }
            Command::Add(text)
        }
        Some("list") | Some("ls") => Command::List,
        Some("done") => Command::Done(parse_number(args.get(1), "done")?),
        Some("rm") | Some("remove") => Command::Remove(parse_number(args.get(1), "rm")?),
        Some(other) => {
            return Err(ParseError(format!(
                "unknown command `{other}`; try add, list, done or rm"
            )))
        }
    };
    Ok(cmd)
}

fn parse_number(arg: Option<&String>, cmd: &str) -> Result<usize, ParseError> {
    let raw = arg.ok_or_else(|| ParseError(format!("{cmd} needs a task number")))?;
    raw.parse::<usize>()
        .map_err(|_| ParseError(format!("`{raw}` is not a task number")))
}

fn store_path() -> PathBuf {
    if let Ok(dir) = env::var("PICO_TODO_FILE") {
        return PathBuf::from(dir);
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".into());
    let mut path = PathBuf::from(home);
    path.push(".pico-todo.txt");
    path
}

fn load(path: &PathBuf) -> Vec<String> {
    fs::read_to_string(path)
        .map(|content| content.lines().map(String::from).collect())
        .unwrap_or_default()
}

fn save(path: &PathBuf, tasks: &[String]) -> std::io::Result<()> {
    fs::write(path, tasks.join("\n"))
}

fn run(cmd: Command) -> String {
    let path = store_path();
    let mut tasks = load(&path);
    match cmd {
        Command::Help => String::from(
            "pico-todo: a tiny to-do list for your terminal\n\
             \n\
             USAGE:\n  \
               pico-todo add <text>   add a task\n  \
               pico-todo list         show all tasks\n  \
               pico-todo done <n>     mark task n as done\n  \
               pico-todo rm <n>       remove task n",
        ),
        Command::List => {
            if tasks.is_empty() {
                String::from("Nothing to do. Enjoy the coffee.")
            } else {
                let mut out = String::new();
                for (i, task) in tasks.iter().enumerate() {
                    let mark = if let Some(rest) = task.strip_prefix("[x] ") {
                        format!("{:>2}. [x] {}", i + 1, rest)
                    } else {
                        format!("{:>2}. [ ] {}", i + 1, task)
                    };
                    out.push_str(&mark);
                    out.push('\n');
                }
                out.trim_end().to_string()
            }
        }
        Command::Add(text) => {
            tasks.push(text);
            save(&path, &tasks).expect("cannot write to-do file");
            format!("Added task {}", tasks.len())
        }
        Command::Done(n) => {
            if n == 0 || n > tasks.len() {
                format!("No task {n}; you have {} task(s)", tasks.len())
            } else if tasks[n - 1].starts_with("[x] ") {
                format!("Task {n} is already done")
            } else {
                let text = tasks[n - 1].clone();
                tasks[n - 1] = format!("[x] {text}");
                save(&path, &tasks).expect("cannot write to-do file");
                format!("Done: {text}")
            }
        }
        Command::Remove(n) => {
            if n == 0 || n > tasks.len() {
                format!("No task {n}; you have {} task(s)", tasks.len())
            } else {
                let text = tasks.remove(n - 1);
                save(&path, &tasks).expect("cannot write to-do file");
                format!("Removed: {text}")
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(cmd) => println!("{}", run(cmd)),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn temp_file() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        env::temp_dir().join(format!("pico-test-{}-{n}", std::process::id()))
    }

    #[test]
    fn parses_add() {
        assert_eq!(parse_args(&args(&["add", "buy", "bread"])), Ok(Command::Add("buy bread".into())));
    }

    #[test]
    fn parses_add_empty_text() {
        assert!(parse_args(&args(&["add"])).is_err());
    }

    #[test]
    fn parses_done_and_rm() {
        assert_eq!(parse_args(&args(&["done", "2"])), Ok(Command::Done(2)));
        assert_eq!(parse_args(&args(&["rm", "3"])), Ok(Command::Remove(3)));
        assert!(parse_args(&args(&["done", "x"])).is_err());
        assert!(parse_args(&args(&["rm"])).is_err());
    }

    #[test]
    fn unknown_command_is_error() {
        assert!(parse_args(&args(&["fly"])).is_err());
    }

    #[test]
    fn empty_help() {
        assert_eq!(parse_args(&args(&[])), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
    }

    #[test]
    fn store_roundtrip() {
        // One test for the file store: the PICO_TODO_FILE env var is
        // process-global, so parallel tests would race on it.
        let tmp = temp_file();
        env::set_var("PICO_TODO_FILE", &tmp);
        fs::remove_file(&tmp).ok();

        run(Command::Add("one".into()));
        run(Command::Add("two".into()));
        let out = run(Command::Done(1));
        assert_eq!(out, "Done: one");
        let out = run(Command::List);
        assert!(out.contains("[x] one"));
        assert!(out.contains("[ ] two"));

        let out = run(Command::Done(5));
        assert_eq!(out, "No task 5; you have 2 task(s)");

        let out = run(Command::Remove(2));
        assert_eq!(out, "Removed: two");
        let out = run(Command::List);
        assert!(out.contains("one"));
        assert!(!out.contains("two"));
        fs::remove_file(&tmp).ok();
    }
}
