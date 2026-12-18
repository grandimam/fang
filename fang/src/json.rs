//! Building JSON text, for `Response::json`. Fang's stand-in for `jsonify`.

/// A JSON value.
///
/// ```
/// let user = Json::object().set("id", 42).set("name", "Ada").set("admin", false);
/// Response::json(user)  // {"id":42,"name":"Ada","admin":false}
/// ```
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// An object with no keys yet.
    pub fn object() -> Json {
        Json::Object(Vec::new())
    }

    /// A list with no items yet.
    pub fn list() -> Json {
        Json::List(Vec::new())
    }

    /// The same object with one more key. On anything but an object, it does nothing.
    pub fn set(mut self, key: &str, value: impl Into<Json>) -> Json {
        if let Json::Object(pairs) = &mut self {
            pairs.push((key.to_string(), value.into()));
        }
        self
    }

    /// The same list with one more item. On anything but a list, it does nothing.
    pub fn push(mut self, value: impl Into<Json>) -> Json {
        if let Json::List(items) = &mut self {
            items.push(value.into());
        }
        self
    }

    /// The value as JSON text.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Json::Int(value) => out.push_str(&value.to_string()),
            // JSON has no NaN or infinity.
            Json::Float(value) if value.is_finite() => out.push_str(&value.to_string()),
            Json::Float(_) => out.push_str("null"),
            Json::Text(text) => write_text(text, out),
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Object(pairs) => {
                out.push('{');
                for (i, (key, value)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_text(key, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_text(text: &str, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32 as usize;
                out.push_str("\\u00");
                out.push(HEX[code / 16] as char);
                out.push(HEX[code % 16] as char);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl From<Json> for String {
    fn from(json: Json) -> String {
        json.to_text()
    }
}

impl From<bool> for Json {
    fn from(value: bool) -> Json {
        Json::Bool(value)
    }
}

impl From<i32> for Json {
    fn from(value: i32) -> Json {
        Json::Int(value as i64)
    }
}

impl From<i64> for Json {
    fn from(value: i64) -> Json {
        Json::Int(value)
    }
}

impl From<u32> for Json {
    fn from(value: u32) -> Json {
        Json::Int(value as i64)
    }
}

impl From<f64> for Json {
    fn from(value: f64) -> Json {
        Json::Float(value)
    }
}

impl From<&str> for Json {
    fn from(value: &str) -> Json {
        Json::Text(value.to_string())
    }
}

impl From<String> for Json {
    fn from(value: String) -> Json {
        Json::Text(value)
    }
}

impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(value: Option<T>) -> Json {
        match value {
            Some(value) => value.into(),
            None => Json::Null,
        }
    }
}

impl<T: Into<Json>> From<Vec<T>> for Json {
    fn from(values: Vec<T>) -> Json {
        Json::List(values.into_iter().map(|value| value.into()).collect())
    }
}
