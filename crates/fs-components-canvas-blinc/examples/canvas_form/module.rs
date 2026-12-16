//! The fake drawing module of the `canvas_form` example.
//!
//! Pattern: Test Double (Port `FormWrite` + the form it serves) – the module behind the host: it keeps the items of the sample,
//! serves them as the form `cards-on-canvas` with the frame kinds, and does what the slots `create` and `move` ask.

use std::sync::{Mutex, PoisonError};

use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, WriteValue,
};
use fs_components_form::load_state::Load;

/// The sample data (made up).
pub const SAMPLE: &str = include_str!("canvas_form.toml");

/// One record: `(channel, text)` pairs and the keys of what it links to.
#[derive(Clone)]
struct Record {
    id: String,
    pairs: Vec<(String, String)>,
    links: Vec<String>,
}

/// Pattern: Test Double – the module that owns the items.
pub struct Module {
    records: Mutex<Vec<Record>>,
    kinds: Vec<Vec<(String, String)>>,
}

fn text(value: &toml::Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn rows(table: &toml::Table, name: &str) -> Vec<toml::Table> {
    table
        .get(name)
        .and_then(toml::Value::as_array)
        .map(|rows| rows.iter().filter_map(|r| r.as_table().cloned()).collect())
        .unwrap_or_default()
}

impl Module {
    /// The module holding the sample.
    pub fn from_sample() -> Self {
        let sample: toml::Table = SAMPLE.parse().expect("the sample is TOML");
        let records = rows(&sample, "item")
            .into_iter()
            .map(|row| Record {
                id: row.get("id").map(text).expect("an id"),
                pairs: row
                    .iter()
                    .filter(|(name, _)| !["id", "links"].contains(&name.as_str()))
                    .map(|(name, value)| (name.clone(), text(value)))
                    .collect(),
                links: row
                    .get("links")
                    .and_then(toml::Value::as_array)
                    .map(|l| l.iter().map(text).collect())
                    .unwrap_or_default(),
            })
            .collect();
        let kinds = rows(&sample, "kind")
            .into_iter()
            .map(|row| row.iter().map(|(n, v)| (n.clone(), text(v))).collect())
            .collect();
        Self {
            records: Mutex::new(records),
            kinds,
        }
    }

    /// The form as the module serves it now.
    pub fn form(&self) -> FormInput {
        let held = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        let mut out: Vec<FormRow> = held
            .iter()
            .map(|r| {
                let pairs: Vec<(&str, &str)> = r
                    .pairs
                    .iter()
                    .map(|(n, v)| (n.as_str(), v.as_str()))
                    .collect();
                let row = FormRow::of(&r.id, &pairs);
                if r.links.is_empty() {
                    row
                } else {
                    let links: Vec<(&str, &str)> =
                        r.links.iter().map(|l| ("links", l.as_str())).collect();
                    row.with_values("links", &links)
                }
            })
            .collect();
        for (at, kind) in self.kinds.iter().enumerate() {
            let pairs: Vec<(&str, &str)> =
                kind.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
            out.push(FormRow::of(&format!("kind-{at}"), &pairs));
        }
        FormInput {
            form: "drawing@1.0.0".to_owned(),
            rows: out,
            channels: Vec::new(),
            may: Vec::new(),
            load: Load::Ready,
            heads: None,
        }
    }

    fn create(&self, args: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        let word = |name: &str| {
            args.iter()
                .find(|a| a.name == name)
                .and_then(|a| match &a.value {
                    WriteValue::Text(t) => Some(t.clone()),
                    _ => None,
                })
        };
        let number = |name: &str| {
            word(name)
                .and_then(|t| t.parse::<f64>().ok())
                .ok_or_else(|| WriteRefused::new("bad-argument"))
        };
        let (x1, y1, x2, y2) = (number("x1")?, number("y1")?, number("x2")?, number("y2")?);
        let kind = word("kind").ok_or_else(|| WriteRefused::new("bad-argument"))?;
        let mut held = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        let id = format!("https://example.org/drawing/new-{}", held.len());
        let mut pairs = vec![
            ("x".to_owned(), x1.min(x2).to_string()),
            ("y".to_owned(), y1.min(y2).to_string()),
            ("width".to_owned(), (x2 - x1).abs().to_string()),
            ("height".to_owned(), (y2 - y1).abs().to_string()),
            ("shape".to_owned(), kind),
        ];
        if (x2 - x1) * (y2 - y1) < 0.0 {
            pairs.push(("rising".to_owned(), "true".to_owned()));
        }
        held.push(Record {
            id: id.clone(),
            pairs,
            links: Vec::new(),
        });
        Ok(WriteDone {
            record: Some(id),
            text: None,
        })
    }
}

impl FormWrite for Module {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        if gesture.trigger == "create" {
            Ok(())
        } else {
            Err(WriteRefused::unbound(gesture.trigger))
        }
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        if gesture.trigger == "create" {
            self.create(args)
        } else {
            Err(WriteRefused::unbound(gesture.trigger))
        }
    }
}
