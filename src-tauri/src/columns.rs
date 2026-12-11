
use rusqlite::types::Value;
use rusqlite::Connection;
use serde::Serialize;

#[derive(Serialize)]
pub struct CustomColumnDef {
    pub key: String,
    pub label: String,
    pub datatype: String,
    pub multiple: bool,
    pub supported: bool,
}

#[derive(Serialize)]
pub struct CellValue {
    pub book: i64,
    pub text: String,
    pub num: Option<f64>,
}

/// The library's custom columns. Composite ones (computed from a template) are listed too, marked as
/// not supported, so the person can see why they are missing from the table.
pub fn custom_columns(conn: &Connection) -> rusqlite::Result<Vec<CustomColumnDef>> {
    let mut stmt = conn.prepare(
        "SELECT label, name, datatype, is_multiple FROM custom_columns \
            WHERE mark_for_delete = 0 ORDER BY id",
    )?;
    let rows = stmt.query_map([], |r| {
        let label: String = r.get(0)?;
        let datatype: String = r.get(2)?;
        Ok(CustomColumnDef {
            key: format!("#{}", label),
            label: r.get(1)?,
            supported: datatype != "composite",
            datatype,
            multiple: r.get::<_, i64>(3)? != 0,
        })
    })?;
    rows.collect()
}

fn number_text(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        format!("{}", f as i64)
    } else {
        format!("{}", f)
    }
}

fn human_size(bytes: f64) -> String {
    if bytes < 1024.0 * 1024.0 {
        format!("{:.0} KB", (bytes / 1024.0).max(1.0))
    } else {
        format!("{:.2} MB", bytes / (1024.0 * 1024.0))
    }
}

fn from_value(v: Value) -> Option<(String, Option<f64>)> {
    match v {
        Value::Integer(i) => Some((i.to_string(), Some(i as f64))),
        Value::Real(f) => Some((number_text(f), Some(f))),
        Value::Text(s) if !s.is_empty() => Some((s, None)),
        _ => None,
    }
}

/// Runs a query that gives (book, value) rows and turns each value into a cell, or none.
fn pairs(
    conn: &Connection,
    sql: &str,
    map: impl Fn(Value) -> Option<(String, Option<f64>)>,
) -> rusqlite::Result<Vec<CellValue>> {
    let mut stmt = conn.prepare(sql)?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let book: i64 = row.get(0)?;
        let v: Value = row.get(1)?;
        if let Some((text, num)) = map(v) {
            out.push(CellValue { book, text, num });
        }
    }
    Ok(out)
}

/// Runs a query that gives (book, text) rows, ordered by book, and joins a book's rows with commas.
fn grouped(conn: &Connection, sql: &str) -> rusqlite::Result<Vec<CellValue>> {
    let mut stmt = conn.prepare(sql)?;
    let mut rows = stmt.query([])?;
    let mut out: Vec<CellValue> = Vec::new();
    while let Some(row) = rows.next()? {
        let book: i64 = row.get(0)?;
        let text: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
        if text.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.book == book => {
                last.text.push_str(", ");
                last.text.push_str(&text);
            }
            _ => out.push(CellValue { book, text, num: None }),
        }
    }
    Ok(out)
}

fn date_part(v: Value) -> Option<(String, Option<f64>)> {
    match v {
        Value::Text(s) if !s.is_empty() => Some((s.chars().take(10).collect(), None)),
        _ => None,
    }
}

/// Long text is stored as HTML. The table shows it as plain text, cut to a length that fits a cell.
fn plain_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            _ => out.push(c),
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut text = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > 300 {
        text = text.chars().take(300).collect::<String>() + "…";
    }
    text
}

fn custom(conn: &Connection, label: &str) -> rusqlite::Result<Vec<CellValue>> {
    let (id, datatype, normalized, display): (i64, String, bool, Option<String>) = conn.query_row(
        "SELECT id, datatype, normalized, display FROM custom_columns WHERE label = ?1 AND mark_for_delete = 0",
        [label],
        |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0, r.get(3)?)),
    )?;
    let is_names = display
        .and_then(|d| serde_json::from_str::<serde_json::Value>(&d).ok())
        .and_then(|v| v.get("is_names").and_then(|b| b.as_bool()))
        .unwrap_or(false);

    if normalized {
        let link = format!(
            "FROM books_custom_column_{id}_link l JOIN custom_column_{id} c ON c.id = l.value ORDER BY l.book, l.id"
        );
        return match datatype.as_str() {
            "series" => {
                let mut stmt = conn.prepare(&format!("SELECT l.book, c.value, l.extra {link}"))?;
                let rows = stmt.query_map([], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<f64>>(2)?))
                })?;
                let mut out = Vec::new();
                for row in rows {
                    let (book, value, extra) = row?;
                    let text = match extra {
                        Some(x) => format!("{} [{}]", value, number_text(x)),
                        None => value,
                    };
                    out.push(CellValue { book, text, num: None });
                }
                Ok(out)
            }
            "rating" => pairs(conn, &format!("SELECT l.book, c.value {link}"), |v| match v {
                Value::Integer(i) if i > 0 => Some(("★".repeat((i / 2) as usize), Some(i as f64))),
                _ => None,
            }),
            _ => {
                let mut out = grouped(conn, &format!("SELECT l.book, c.value {link}"))?;
                if is_names {
                    for c in &mut out {
                        c.text = c.text.replace('|', ",");
                    }
                }
                Ok(out)
            }
        };
    }

    // A composite column is worked out from a template and has no stored values.
    if datatype == "composite" {
        return Ok(vec![]);
    }
    let sql = format!("SELECT book, value FROM custom_column_{id} WHERE value IS NOT NULL ORDER BY book");
    match datatype.as_str() {
        "bool" => pairs(conn, &sql, |v| match v {
            Value::Integer(i) => Some((if i != 0 { "Yes" } else { "No" }.to_string(), Some(i as f64))),
            _ => None,
        }),
        "comments" => pairs(conn, &sql, |v| match v {
            Value::Text(s) => {
                let t = plain_text(&s);
                (!t.is_empty()).then_some((t, None))
            }
            _ => None,
        }),
        "datetime" => pairs(conn, &sql, |v| match date_part(v) {
            Some((s, _)) if !s.starts_with("0101") => Some((s, None)),
            _ => None,
        }),
        _ => pairs(conn, &sql, from_value),
    }
}

/// One column's values, for every book that has one.
pub fn values(conn: &Connection, key: &str) -> Result<Vec<CellValue>, String> {
    let found = match key {
        "publisher" => grouped(
            conn,
            "SELECT l.book, p.name FROM books_publishers_link l JOIN publishers p ON p.id = l.publisher ORDER BY l.book, l.id",
        ),
        "languages" => grouped(
            conn,
            "SELECT l.book, g.lang_code FROM books_languages_link l JOIN languages g ON g.id = l.lang_code ORDER BY l.book, l.item_order",
        )
        .map(|mut v| {
            for c in &mut v {
                c.text = c
                    .text
                    .split(", ")
                    .map(|code| {
                        isolang::Language::from_639_3(code)
                            .map(|l| l.to_name().to_string())
                            .unwrap_or_else(|| code.to_string())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
            }
            v
        }),
        "formats" => grouped(conn, "SELECT book, upper(format) FROM data ORDER BY book, format"),
        "size" => pairs(conn, "SELECT book, SUM(uncompressed_size) FROM data GROUP BY book", |v| match v {
            Value::Integer(i) if i > 0 => Some((human_size(i as f64), Some(i as f64))),
            _ => None,
        }),
        "pubdate" => pairs(
            conn,
            "SELECT id, substr(pubdate, 1, 10) FROM books WHERE pubdate IS NOT NULL AND substr(pubdate, 1, 4) <> '0101'",
            date_part,
        ),
        "timestamp" => pairs(conn, "SELECT id, substr(timestamp, 1, 10) FROM books WHERE timestamp IS NOT NULL", date_part),
        "last_modified" => pairs(conn, "SELECT id, substr(last_modified, 1, 10) FROM books WHERE last_modified IS NOT NULL", date_part),
        k if k.starts_with('#') => custom(conn, &k[1..]),
        _ => return Err(format!("Unknown column {}", key)),
    };
    found.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::plain_text;

    #[test]
    fn long_text_becomes_one_plain_line() {
        assert_eq!(plain_text("<p>Tom &amp; <b>Jerry</b></p>\n<p>again</p>"), "Tom & Jerry again");
        assert_eq!(plain_text("<p></p>"), "");
        let long = "a".repeat(400);
        assert_eq!(plain_text(&long).chars().count(), 301);
    }
}
