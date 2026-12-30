//! What `show` may print and `put` may write: a list of known fields and their shapes.
//! Anything not listed is hidden in `show` and refused by `put`, so a new field or a new ID
//! number stays hidden until someone lists it here.
use super::answers::{Answers, LANGUAGE_PROOF, MARITAL, as_bool, id_kinds, is_day, questions};
use super::draft::HIDDEN;
use super::judge::KINDS;
use serde_json::{Map, Value, json};

/// Stands where a known field holds a value of a shape paperbeaver does not know.
pub const ODD: &str = "(hidden: not in the expected form)";

#[derive(Clone, Copy)]
enum Shape {
    /// An ID number: never shown.
    Id,
    Text,
    Phone,
    Day,
    Bool,
    Year,
    /// One of these words.
    Of(&'static [&'static str]),
    Kind,
    Name,
    List(&'static Shape),
    Table(&'static [(&'static str, Shape)]),
}
use Shape::*;

const PERSON: Shape = Table(&[("family", Text), ("given", Text)]);
const STAY: Shape = Table(&[("country", Text), ("from", Day), ("to", Day)]);

fn shape(key: &str) -> Option<Shape> {
    Some(match key {
        "method" | "service_language" | "accommodation" | "certificate" | "city" => Text,
        "uci" => Id,
        "name" => PERSON,
        "other_names" => List(&Name),
        "name_changed_since_pr"
        | "prohibitions_none"
        | "representative"
        | "consent_mp"
        | "consent_electors" => Bool,
        "marital_status" => Of(MARITAL),
        "language_proof" => Of(LANGUAGE_PROOF),
        "birth_date" | "pr_date" | "sign_date" => Day,
        "contact" => Table(&[
            ("address", Text),
            ("postal_code", Text),
            ("phone", Phone),
            ("email", Text),
        ]),
        "temp_periods" => List(&Table(&[("from", Day), ("to", Day), ("status", Text)])),
        "trips" => List(&Table(&[
            ("left", Day),
            ("returned", Day),
            ("country", Text),
            ("gap_joined", Bool),
            ("stays", List(&STAY)),
        ])),
        "addresses" => List(&Table(&[
            ("from", Day),
            ("to", Day),
            ("address", Text),
            ("city", Text),
            ("country", Text),
            ("postal_code", Text),
            ("province", Text),
        ])),
        "activities" => List(&Table(&[
            ("from", Day),
            ("to", Day),
            ("what", Text),
            ("organization", Text),
            ("employer", Text),
            ("school", Text),
            ("city", Text),
            ("country", Text),
            ("province", Text),
        ])),
        "taxes" => Table(&[
            ("sin", Id),
            (
                "years",
                List(&Table(&[
                    ("year", Year),
                    ("required", Bool),
                    ("filed", Bool),
                ])),
            ),
            ("cra_consent", Bool),
        ]),
        "other_status" => List(&Table(&[("country", Text), ("status", Text)])),
        "passports" => List(&Table(&[
            ("number", Id),
            ("country", Text),
            ("issued", Day),
            ("expires", Day),
            ("holder", PERSON),
        ])),
        "ids" => List(&Kind),
        "police_certificates" => List(&Table(&[("country", Text), ("issued", Day)])),
        _ => return None,
    })
}

/// `v` with everything that is not of a known shape replaced; counts what was left out.
fn show(s: Shape, v: &Value, hidden: &mut usize) -> Value {
    let fits = match (s, v) {
        (_, Value::Null) => true,
        (Id, _) => return json!(HIDDEN),
        (Text, Value::String(_)) | (Phone, Value::String(_) | Value::Number(_)) => true,
        (Day, Value::String(d)) => d.is_empty() || d == "present" || is_day(d),
        (Bool, _) => as_bool(v).is_boolean(),
        (Year, _) => v.as_i64().is_some_and(|y| (1900..=2100).contains(&y)),
        (Of(words), Value::String(w)) => words.contains(&w.as_str()),
        (Kind, Value::String(w)) => id_kinds().contains(&w.as_str()),
        (Name, Value::String(_)) => true,
        (Name, Value::Object(_)) => return show(PERSON, v, hidden),
        (List(item), Value::Array(a)) => {
            return a.iter().map(|x| show(*item, x, hidden)).collect();
        }
        (Table(fields), Value::Object(o)) => {
            let mut out = Map::new();
            for (k, x) in o {
                match fields.iter().find(|f| f.0 == k) {
                    Some((_, f)) => {
                        out.insert(k.clone(), show(*f, x, hidden));
                    }
                    None => *hidden += 1,
                }
            }
            return Value::Object(out);
        }
        _ => false,
    };
    if fits {
        return v.clone();
    }
    *hidden += 1;
    json!(ODD)
}

/// Where each answer came from and what backs it. Marks and anything else stay hidden.
fn show_private(key: &str, v: &Value) -> Option<Value> {
    let by_question = |keep: &dyn Fn(&Value) -> Option<Value>| {
        let out: Map<String, Value> = v
            .as_object()?
            .iter()
            .filter(|(k, _)| shape(k).is_some())
            .filter_map(|(k, x)| Some((k.clone(), keep(x)?)))
            .collect();
        Some(Value::Object(out))
    };
    let word = |x: &Value| {
        x.as_str()
            .is_some_and(|w| KINDS.contains(&w) || w == "owner" || w == "derived")
            .then(|| x.clone())
    };
    let day = |x: &Value| x.as_str().is_some_and(is_day).then(|| x.clone());
    match key {
        "_sources" => by_question(&word),
        "_collected" => by_question(&day),
        "_proofs" => by_question(&|list| {
            let rows = list.as_array()?.iter().filter_map(Value::as_object);
            Some(
                rows.map(|p| {
                    let image = p.get("image").and_then(Value::as_str).filter(|n| {
                        n.chars()
                            .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
                    });
                    json!({"image": image, "taken": p.get("taken").and_then(&day)})
                })
                .collect(),
            )
        }),
        _ => None,
    }
}

/// The answers safe to print for an agent or a pipe, and how many unknown things were left out.
pub fn masked(a: &Answers) -> (Answers, usize) {
    let mut out = Map::new();
    let mut hidden = 0;
    for (k, v) in a {
        if k.starts_with('_') {
            out.extend(show_private(k, v).map(|x| (k.clone(), x)));
        } else if let Some(s) = shape(k) {
            out.insert(k.clone(), show(s, v, &mut hidden));
        } else {
            hidden += 1;
        }
    }
    (out, hidden)
}

/// Is `v` built the way `s` says? Words and dates are left to `answers` to judge.
fn check(s: Shape, v: &Value, at: &str) -> Result<(), String> {
    let plain = !matches!(v, Value::Object(_) | Value::Array(_));
    let fine = match (s, v) {
        (_, Value::String(w)) if w == HIDDEN || w == ODD => {
            return Err(format!(
                "[{at}] still holds the text `show` prints for a hidden value: write the real value, or leave the line out"
            ));
        }
        (Id | Text | Phone | Day | Bool | Year | Of(_), _) => plain,
        (Kind, Value::String(w)) => id_kinds().contains(&w.as_str()),
        (Name, Value::String(_)) => true,
        (Name, Value::Object(_)) => return check(PERSON, v, at),
        (List(item), Value::Array(a)) => {
            return a.iter().try_for_each(|x| check(*item, x, at));
        }
        (Table(fields), Value::Object(o)) => {
            for (k, x) in o {
                let Some((name, f)) = fields.iter().find(|f| f.0 == k) else {
                    let names: Vec<&str> = fields.iter().map(|f| f.0).collect();
                    return Err(format!(
                        "[{at}] has a field that is not one of: {}",
                        names.join(", ")
                    ));
                };
                check(*f, x, &format!("{at}.{name}"))?;
            }
            true
        }
        (Kind, _) => false,
        _ => false,
    };
    if fine {
        return Ok(());
    }
    Err(match s {
        Kind => format!("[{at}] takes only these kinds: {}", id_kinds().join(", ")),
        List(_) => format!("[{at}] must be a list"),
        Table(_) | Name => format!("[{at}] must be a table"),
        _ => format!("[{at}] must be one plain value"),
    })
}

/// Refuses a `put` with a key or shape paperbeaver does not know. The message names only
/// known fields, never what the file holds: that could be an ID number.
pub fn check_part(part: &Answers) -> Result<(), String> {
    for (k, v) in part.iter().filter(|(k, _)| !k.starts_with('_')) {
        let Some(s) = shape(k) else {
            let names: Vec<&str> = questions().iter().map(|q| q.0).collect();
            return Err(format!(
                "the file has a key that is not one of: {}; nothing was written",
                names.join(", ")
            ));
        };
        check(s, v, k)?;
    }
    Ok(())
}
