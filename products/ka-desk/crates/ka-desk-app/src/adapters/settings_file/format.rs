//! The settings file's whole-file shape: exactly `instances` and, optionally, `last_open` (CP-28).

use std::io;
use std::path::{Path, PathBuf};

use ka_desk_core::{InstanceEntry, LastOpen, Setting, Unreadable};
use serde_json::{Map, Value, json};

/// Reads the whole file or none of it: any key outside the shape, any missing value, any value of
/// the wrong kind, a relative path, an empty project name or a folder listed twice makes it
/// unreadable, and nothing of it is mapped (CP-29).
pub(super) fn parse(bytes: &[u8]) -> Result<Setting, Unreadable> {
    let root: Value = serde_json::from_slice(bytes).map_err(|_| Unreadable::NotParseable)?;
    let root = object(&root, &["instances", "last_open"])?;
    let listed = root
        .get("instances")
        .ok_or(Unreadable::MissingValue)?
        .as_array()
        .ok_or(Unreadable::WrongKind)?;
    let instances = listed.iter().map(instance).collect::<Result<Vec<_>, _>>()?;
    let last_open = root.get("last_open").map(last_open).transpose()?;
    for (index, entry) in instances.iter().enumerate() {
        if instances[..index]
            .iter()
            .any(|seen| seen.folder == entry.folder)
        {
            return Err(Unreadable::WrongKind);
        }
    }
    Ok(Setting {
        instances,
        last_open,
    })
}

/// The file's bytes for a setting: only the keys CP-28 lists, and only those with a value.
pub(super) fn render(setting: &Setting) -> io::Result<Vec<u8>> {
    let instances = setting
        .instances
        .iter()
        .map(|entry| {
            let mut object = Map::new();
            object.insert("folder".into(), text(&entry.folder)?);
            if let Some(core) = &entry.chosen_core {
                object.insert("core".into(), text(core)?);
            }
            Ok(Value::Object(object))
        })
        .collect::<io::Result<Vec<_>>>()?;
    let mut root = Map::new();
    root.insert("instances".into(), Value::Array(instances));
    if let Some(open) = &setting.last_open {
        let last_open = json!({ "instance": text(&open.instance)?, "project": open.project });
        root.insert("last_open".into(), last_open);
    }
    serde_json::to_vec_pretty(&Value::Object(root)).map_err(io::Error::other)
}

fn text(path: &Path) -> io::Result<Value> {
    path.to_str()
        .map(|text| Value::String(text.to_string()))
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
}

fn object<'a>(value: &'a Value, allowed: &[&str]) -> Result<&'a Map<String, Value>, Unreadable> {
    let object = value.as_object().ok_or(Unreadable::WrongKind)?;
    if object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err(Unreadable::UnknownKey);
    }
    Ok(object)
}

fn instance(value: &Value) -> Result<InstanceEntry, Unreadable> {
    let object = object(value, &["folder", "core"])?;
    Ok(InstanceEntry {
        folder: absolute(object.get("folder").ok_or(Unreadable::MissingValue)?)?,
        chosen_core: object.get("core").map(absolute).transpose()?,
    })
}

fn last_open(value: &Value) -> Result<LastOpen, Unreadable> {
    let object = object(value, &["instance", "project"])?;
    let project = object
        .get("project")
        .ok_or(Unreadable::MissingValue)?
        .as_str()
        .ok_or(Unreadable::WrongKind)?;
    let instance = absolute(object.get("instance").ok_or(Unreadable::MissingValue)?)?;
    if project.is_empty() {
        return Err(Unreadable::MissingValue);
    }
    Ok(LastOpen {
        instance,
        project: project.to_string(),
    })
}

fn absolute(value: &Value) -> Result<PathBuf, Unreadable> {
    let path = PathBuf::from(value.as_str().ok_or(Unreadable::WrongKind)?);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(Unreadable::WrongKind)
    }
}
