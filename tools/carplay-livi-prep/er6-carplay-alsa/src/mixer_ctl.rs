//! Data only. No shell, process launcher, or device access.
pub const NAMES: [&str; 3] = [
    "Asp Primary-Balance",
    "Asp Primary-Fader",
    "Asp Arkamys-Type",
];

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub dry_run: bool,
    pub argv: Vec<String>,
}

fn command(name: &str, value: Option<&str>) -> Command {
    let op = if value.is_some() { "cset" } else { "cget" };
    let mut argv = vec!["amixer".into(), op.into(), format!("name={name}")];
    if let Some(v) = value {
        argv.push(v.to_owned());
    }
    Command { dry_run: true, argv }
}

pub fn snapshot_plan() -> [Command; 3] {
    NAMES.map(|name| command(name, None))
}

fn unique<'a>(mut lines: impl Iterator<Item = &'a str>) -> Result<&'a str, &'static str> {
    let value = lines.next().ok_or("missing field")?;
    if lines.next().is_some() {
        return Err("duplicate field");
    }
    Ok(value)
}

fn field<'a>(line: &'a str, key: &str) -> Result<&'a str, &'static str> {
    unique(line.split(',').filter_map(|part| part.trim().strip_prefix(key)))
}

fn number(s: &str) -> Result<i32, &'static str> {
    s.trim().parse().map_err(|_| "invalid integer")
}

/// Parse one cget response, requiring numeric values and advertised bounds.
pub fn parse_cget(name: &str, text: &str) -> Result<Vec<i32>, &'static str> {
    let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty());
    let header = lines.next().ok_or("empty response")?;
    if !NAMES.contains(&name) || field(header, "name=")? != format!("'{name}'")
        || field(header, "iface=")? != "MIXER"
    {
        return Err("unexpected control");
    }
    let mut meta = None;
    let mut values = None;
    for line in lines {
        if let Some(s) = line.strip_prefix(';') {
            if s.trim().starts_with("type=") && meta.replace(s).is_some() {
                return Err("duplicate metadata");
            }
        } else if let Some(s) = line.strip_prefix(':') {
            let data = s.trim().strip_prefix("values=").ok_or("invalid values")?;
            if values.replace(data).is_some() {
                return Err("duplicate values");
            }
        } else {
            return Err("unexpected line");
        }
    }
    let info = meta.ok_or("missing metadata")?;
    let count = number(field(info, "values=")?)?;
    let (min, max) = match field(info, "type=")? {
        "INTEGER" => (number(field(info, "min=")?)?, number(field(info, "max=")?)?),
        "ENUMERATED" => {
            let items = number(field(info, "items=")?)?;
            if items <= 0 {
                return Err("empty enumeration");
            }
            (0, items - 1)
        }
        _ => return Err("unsupported type"),
    };
    let raw = values.ok_or("missing values")?;
    if count <= 0 || raw.split(',').count() != count as usize {
        return Err("wrong value count");
    }
    raw.split(',').map(|s| {
        let n = number(s)?;
        if !(min..=max).contains(&n) {
            return Err("out of range");
        }
        Ok(n)
    }).collect()
}

#[derive(Debug)]
pub struct Snapshot([String; 3]);

impl Snapshot {
    /// Require all three responses in snapshot_plan order before starting a session.
    pub fn parse(responses: [&str; 3]) -> Result<Self, &'static str> {
        let mut values = [String::new(), String::new(), String::new()];
        for (i, text) in responses.iter().enumerate() {
            values[i] = parse_cget(NAMES[i], text)?.iter()
                .map(i32::to_string).collect::<Vec<_>>().join(",");
        }
        Ok(Self(values))
    }

    /// Prepare on capture, retain for both normal and error exits.
    pub fn restore_plan(&self) -> [Command; 3] {
        std::array::from_fn(|i| command(NAMES[i], Some(&self.0[i])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(i: usize) -> String {
        format!("numid=1,iface=MIXER,name='{}'\n ; type=INTEGER,access=rw------,values=2,min=-10,max=10,step=1\n : values=-3,4\n", NAMES[i])
    }

    const ENUM: &str = "numid=3,iface=MIXER,name='Asp Arkamys-Type'\n ; type=ENUMERATED,access=rw------,values=1,items=2\n ; Item #0 'Off'\n ; Item #1 'On'\n : values=1";

    #[test]
    fn integer_pair() {
        assert_eq!(parse_cget(NAMES[0], &response(0)).unwrap(), [-3,4]);
    }

    #[test]
    fn enum_index() {
        assert_eq!(parse_cget(NAMES[2], ENUM).unwrap(), [1]);
        assert!(parse_cget(NAMES[2], &ENUM.replace(": values=1", ": values=2")).is_err());
    }

    #[test]
    fn snapshot_is_read_plan() {
        for (c, name) in snapshot_plan().iter().zip(NAMES) {
            assert!(c.dry_run);
            assert_eq!(c.argv[1], "cget");
            assert_eq!(c.argv[2], format!("name={name}"));
        }
    }

    #[test]
    fn exact_restore() {
        let s = Snapshot::parse([&response(0), &response(1), ENUM]).unwrap();
        let plan = s.restore_plan();
        assert!(plan.iter().all(|c| c.dry_run && c.argv[1] == "cset"));
        assert_eq!(plan[0].argv[3], "-3,4");
        assert_eq!(plan[2].argv[3], "1");
    }

    #[test]
    fn refuse_incomplete_or_misordered() {
        assert!(Snapshot::parse([&response(1), &response(0), ENUM]).is_err());
        assert!(Snapshot::parse([&response(0), &response(1), ""]).is_err());
    }

    #[test]
    fn reject_malformed() {
        for bad in ["11,0", "0", "1,2;echo", "1,2\n : values=0,0", "1,2,3"] {
            assert!(parse_cget(NAMES[0], &response(0).replace("-3,4", bad)).is_err());
        }
        assert!(parse_cget("other", &response(0)).is_err());
    }
}
