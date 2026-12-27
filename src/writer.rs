//! The writer: who mints identifiers, and the state that proves its counter is current
//! (ADR-023 sections 2.3 and 2.9; spec 017).
//!
//! A writer is one tool, agent or clone. It mints under a **prefix**: a root prefix (`w` and ten
//! characters of `a-z2-7`, drawn once from the system's random source) or a prefix delegated from
//! one (`<root>_N`). The prefix and the next counter belong to the writer and stay outside the files.
//! Where they come from, in order: `--prefix` and `--start`, the environment, the writer's state
//! file, and a fresh draw.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The alphabet of a root prefix after the `w`: 32 symbols, 5 bits each.
const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// Characters drawn after the `w` of a root prefix (50 bits, ADR-023 section 2.3).
pub const ROOT_CHARS: usize = 10;

/// The environment variable that gives the prefix of a writer that has no state file (CI jobs, agents).
pub const ENV_WRITER: &str = "RELATE_GRAM_WRITER";
/// The environment variable that gives the next counter of that prefix (default 1).
pub const ENV_COUNTER: &str = "RELATE_GRAM_COUNTER";

/// A writer prefix: a root prefix, or a root prefix with delegations appended.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Prefix(String);

impl Prefix {
    /// Parse a prefix given by a person: a root prefix is "`w` + 8 to 10 characters of `a-z2-7`"
    /// (eight is the least a closed team may use, ADR-023 section 2.3), and each delegation appends
    /// `_` and a decimal number.
    pub fn parse(text: &str) -> Result<Prefix, String> {
        let mut parts = text.split('_');
        let root = parts.next().unwrap_or("");
        let rule = "a prefix is `w` followed by 8 to 10 characters of a-z2-7, then any number of \
                    `_` and a decimal number (ADR-023 section 2.3)";
        let Some(rest) = root.strip_prefix('w') else {
            return Err(format!("`{text}` is not a writer prefix: {rule}"));
        };
        if !(8..=ROOT_CHARS).contains(&rest.len())
            || !rest
                .bytes()
                .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
        {
            return Err(format!("`{text}` is not a writer prefix: {rule}"));
        }
        for d in parts {
            if d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("`{text}` is not a writer prefix: {rule}"));
            }
        }
        Ok(Prefix(text.to_string()))
    }

    /// Draw a root prefix from the operating system's random source.
    pub fn draw() -> Result<Prefix, String> {
        let mut bytes = [0u8; ROOT_CHARS];
        getrandom::fill(&mut bytes).map_err(|e| {
            format!("cannot draw a writer prefix from the system's random source: {e}")
        })?;
        let mut s = String::with_capacity(1 + ROOT_CHARS);
        s.push('w');
        for b in bytes {
            // 32 symbols, 5 bits: every value of the low 5 bits is equally likely.
            s.push(ALPHABET[(b & 31) as usize] as char);
        }
        Ok(Prefix(s))
    }

    /// The prefix handed to the `n`th sub-agent of this writer.
    pub fn delegate(&self, n: u64) -> Prefix {
        Prefix(format!("{}_{n}", self.0))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The minted identifier `<prefix>.<counter>` (ADR-023 section 2.3).
    pub fn identifier(&self, counter: u64) -> String {
        format!("{}.{counter}", self.0)
    }
}

impl std::fmt::Display for Prefix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What the process's environment says: variables and the home of a user's configuration.
#[derive(Clone, Debug, Default)]
pub struct Env {
    pub writer: Option<String>,
    pub counter: Option<String>,
    pub xdg_config_home: Option<String>,
    pub home: Option<String>,
    pub appdata: Option<String>,
}

impl Env {
    pub fn from_process() -> Env {
        let get = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Env {
            writer: get(ENV_WRITER),
            counter: get(ENV_COUNTER),
            xdg_config_home: get("XDG_CONFIG_HOME"),
            home: get("HOME"),
            appdata: get("APPDATA"),
        }
    }

    /// `relate-gram/writer` under `$XDG_CONFIG_HOME`, else `$HOME/.config`, else `%APPDATA%`.
    pub fn state_path(&self) -> Result<PathBuf, String> {
        let base = if let Some(x) = &self.xdg_config_home {
            PathBuf::from(x)
        } else if let Some(h) = &self.home {
            Path::new(h).join(".config")
        } else if let Some(a) = &self.appdata {
            PathBuf::from(a)
        } else {
            return Err(
                "no configuration directory for the writer state (XDG_CONFIG_HOME, HOME and APPDATA \
                 are unset); give --prefix"
                    .to_string(),
            );
        };
        Ok(base.join("relate-gram").join("writer"))
    }
}

/// The state file: the writer's own prefix and next counter, and the next delegation number of each
/// prefix that delegated.
///
/// The file is plain text. The first line is the prefix and the second the next counter (both empty
/// when the file holds only delegations); each further line is `<prefix> <next delegation number>`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub prefix: Option<Prefix>,
    pub next: u64,
    pub delegations: BTreeMap<Prefix, u64>,
}

impl State {
    pub fn parse(text: &str, name: &str) -> Result<State, String> {
        let bad = |why: &str| format!("the writer state {name} is malformed: {why}");
        let mut lines = text.lines();
        let first = lines.next().unwrap_or("").trim();
        let second = lines.next().unwrap_or("").trim();
        let mut st = State::default();
        if !first.is_empty() {
            st.prefix = Some(Prefix::parse(first).map_err(|e| bad(&e))?);
            st.next = second
                .parse::<u64>()
                .map_err(|_| bad("the second line is the next counter, a number"))?;
        } else if !second.is_empty() {
            return Err(bad("a counter without a prefix"));
        }
        for line in lines {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (p, n) = line
                .split_once(' ')
                .ok_or_else(|| bad("a delegation line is `<prefix> <number>`"))?;
            let prefix = Prefix::parse(p).map_err(|e| bad(&e))?;
            let n = n
                .trim()
                .parse::<u64>()
                .map_err(|_| bad("a delegation number is a number"))?;
            st.delegations.insert(prefix, n);
        }
        Ok(st)
    }

    pub fn render(&self) -> String {
        let mut out = match &self.prefix {
            Some(p) => format!("{p}\n{}\n", self.next),
            None => "\n\n".to_string(),
        };
        for (p, n) in &self.delegations {
            out.push_str(&format!("{p} {n}\n"));
        }
        out
    }
}

/// Where a writer's prefix came from, which decides whether the state file is changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flag,
    Environment,
    File,
    Drawn,
}

/// A writer ready to mint: its prefix, the first counter to use, and where both came from.
#[derive(Clone, Debug)]
pub struct Writer {
    pub prefix: Prefix,
    pub start: u64,
    pub source: Source,
}

/// An exclusive lock on the writer state, held while a run reads and changes it. Removing the file
/// releases it.
pub struct Lock {
    path: PathBuf,
}

impl Lock {
    pub fn take(state: &Path) -> Result<Lock, String> {
        let path = state.with_file_name("writer.lock");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => Ok(Lock { path }),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(format!(
                "another identify of this writer is running (the lock {} exists); remove it if \
                 no run is active",
                path.display()
            )),
            Err(e) => Err(format!("cannot take the lock {}: {e}", path.display())),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn read_state(path: &Path) -> Result<Option<State>, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => State::parse(&t, &path.display().to_string()).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!(
            "cannot read the writer state {}: {e}",
            path.display()
        )),
    }
}

fn write_state(path: &Path, st: &State) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let tmp = path.with_file_name(format!(".writer.{}.tmp", std::process::id()));
    std::fs::write(&tmp, st.render())
        .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot write {}: {e}", path.display())
    })
}

/// The writer's state in use during a run: the lock (when the file is involved) and what was read.
pub struct Session {
    path: Option<PathBuf>,
    state: State,
    _lock: Option<Lock>,
}

/// Resolve the writer of a run (spec 017, Assumptions): `--prefix` and `--start`; else the
/// environment; else the state file; else a fresh draw. With the file involved, a lock is held until
/// the session ends.
pub fn resolve(
    flag_prefix: Option<&Prefix>,
    flag_start: Option<u64>,
    env: &Env,
) -> Result<(Writer, Session), String> {
    if let Some(p) = flag_prefix {
        let session = Session {
            path: None,
            state: State::default(),
            _lock: None,
        };
        return Ok((
            Writer {
                prefix: p.clone(),
                start: flag_start.unwrap_or(1),
                source: Source::Flag,
            },
            session,
        ));
    }
    if let Some(w) = &env.writer {
        let prefix = Prefix::parse(w).map_err(|e| format!("{ENV_WRITER}: {e}"))?;
        let start = match &env.counter {
            Some(c) => c
                .parse::<u64>()
                .map_err(|_| format!("{ENV_COUNTER} is a number, not `{c}`"))?,
            None => 1,
        };
        return Ok((
            Writer {
                prefix,
                start,
                source: Source::Environment,
            },
            Session {
                path: None,
                state: State::default(),
                _lock: None,
            },
        ));
    }
    let path = env.state_path()?;
    let lock = Lock::take(&path)?;
    let state = read_state(&path)?.unwrap_or_default();
    let (prefix, start, source) = match &state.prefix {
        Some(p) => (p.clone(), state.next, Source::File),
        None => (Prefix::draw()?, 1, Source::Drawn),
    };
    Ok((
        Writer {
            prefix,
            start,
            source,
        },
        Session {
            path: Some(path),
            state,
            _lock: Some(lock),
        },
    ))
}

impl Session {
    /// Record that the writer used counters up to (not including) `next`. Does nothing when the
    /// prefix came from a flag or the environment.
    pub fn reserve(&mut self, writer: &Writer, next: u64) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        self.state.prefix = Some(writer.prefix.clone());
        self.state.next = next;
        write_state(path, &self.state)
    }
}

/// The next sub-prefix of `base`: record the delegation in the state file and return the prefix.
///
/// The file is changed whichever way `base` was given. A file that holds no prefix of its own gets
/// one only when `base` was drawn here.
pub fn delegate(
    flag_prefix: Option<&Prefix>,
    flag_start: Option<u64>,
    env: &Env,
) -> Result<Prefix, String> {
    let (writer, mut session) = resolve(flag_prefix, flag_start, env)?;
    let path = env.state_path()?;
    // A flag or environment prefix has no session on the file; take it now.
    let _own_lock;
    let mut state;
    if session.path.is_some() {
        state = std::mem::take(&mut session.state);
    } else {
        _own_lock = Lock::take(&path)?;
        state = read_state(&path)?.unwrap_or_default();
    }
    let n = state.delegations.get(&writer.prefix).copied().unwrap_or(1);
    let Some(after) = n.checked_add(1) else {
        return Err(format!(
            "the prefix {} has handed out every sub-prefix number; take a new prefix",
            writer.prefix
        ));
    };
    let sub = writer.prefix.delegate(n);
    state.delegations.insert(writer.prefix.clone(), after);
    if writer.source == Source::Drawn {
        state.prefix = Some(writer.prefix.clone());
        state.next = 1;
    }
    write_state(&path, &state)?;
    Ok(sub)
}

/// Whether `id` is minted-form text under a prefix of this writer family (used by the property
/// generator to refuse values that would take the reserved form).
pub fn is_minted_form(id: &str) -> bool {
    crate::layout::is_minted_form(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_and_delegated_prefixes_parse_and_others_do_not() {
        assert!(Prefix::parse("w4k2m7qxa3c").is_ok());
        assert!(Prefix::parse("w4k2m7qxa3c_2").is_ok());
        assert!(Prefix::parse("w4k2m7qxa3c_2_11").is_ok());
        assert!(Prefix::parse("w4k2m7qxa").is_ok()); // eight is the least
        for bad in [
            "",
            "w",
            "x4k2m7qxa3c",
            "w4k2m7q",
            "w4k2m7qxa3cd",
            "w4k2m7qxa3c_",
            "w4k2m7qxa3c_x",
            "w4k2m7qxa3c.2",
            "W4k2m7qxa3c",
            "w4k2m781a3c", // 8 and 1 are not in a-z2-7
        ] {
            assert!(Prefix::parse(bad).is_err(), "{bad} should be refused");
        }
    }

    #[test]
    fn a_drawn_root_prefix_has_the_right_alphabet_and_length_and_is_distinct() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..10_000 {
            let p = Prefix::draw().unwrap();
            let s = p.as_str();
            assert_eq!(s.len(), 1 + ROOT_CHARS);
            assert!(s.starts_with('w'));
            assert!(s[1..].bytes().all(|b| ALPHABET.contains(&b)));
            assert!(Prefix::parse(s).is_ok());
            assert!(seen.insert(s.to_string()), "a prefix repeated: {s}");
        }
    }

    #[test]
    fn identifiers_and_delegation() {
        let p = Prefix::parse("w4k2m7qxa3c").unwrap();
        assert_eq!(p.identifier(17), "w4k2m7qxa3c.17");
        assert_eq!(p.delegate(2).as_str(), "w4k2m7qxa3c_2");
        assert_eq!(p.delegate(2).delegate(1).identifier(5), "w4k2m7qxa3c_2_1.5");
    }

    #[test]
    fn state_round_trips_and_malformed_state_names_the_file() {
        let mut st = State {
            prefix: Some(Prefix::parse("w4k2m7qxa3c").unwrap()),
            next: 41,
            delegations: BTreeMap::new(),
        };
        st.delegations
            .insert(Prefix::parse("w4k2m7qxa3c").unwrap(), 3);
        let text = st.render();
        assert_eq!(text, "w4k2m7qxa3c\n41\nw4k2m7qxa3c 3\n");
        assert_eq!(State::parse(&text, "f").unwrap(), st);
        // delegations only: no prefix lines
        let only = State {
            prefix: None,
            next: 0,
            delegations: st.delegations.clone(),
        };
        assert_eq!(State::parse(&only.render(), "f").unwrap(), only);
        for bad in [
            "nonsense\n1\n",
            "w4k2m7qxa3c\nx\n",
            "\n5\n",
            "w4k2m7qxa3c\n1\nbad\n",
        ] {
            let e = State::parse(bad, "/cfg/writer").unwrap_err();
            assert!(e.contains("/cfg/writer"), "{e}");
        }
    }

    #[test]
    fn state_path_follows_the_order_of_the_environment() {
        let mut env = Env {
            xdg_config_home: Some("/x".into()),
            home: Some("/h".into()),
            appdata: Some("/a".into()),
            ..Env::default()
        };
        assert_eq!(
            env.state_path().unwrap(),
            Path::new("/x/relate-gram/writer")
        );
        env.xdg_config_home = None;
        assert_eq!(
            env.state_path().unwrap(),
            Path::new("/h/.config/relate-gram/writer")
        );
        env.home = None;
        assert_eq!(
            env.state_path().unwrap(),
            Path::new("/a/relate-gram/writer")
        );
        env.appdata = None;
        assert!(env.state_path().is_err());
    }

    #[test]
    fn the_lock_is_exclusive() {
        let dir = std::env::temp_dir().join(format!("relate-gram-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let state = dir.join("relate-gram").join("writer");
        let first = Lock::take(&state).unwrap();
        let second = Lock::take(&state);
        assert!(second.is_err());
        drop(first);
        assert!(Lock::take(&state).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
