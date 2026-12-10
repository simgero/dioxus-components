//! Filter, sort and page through records.

use dioxus::prelude::*;

/// Filter, sort and page through records.
#[component]
pub fn DataTable(
    caption: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    #[props(default = 10)] page_size: usize,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut query = use_signal(String::new);
    let mut sorting = use_signal(|| None::<(usize, bool)>);
    let mut page = use_signal(|| 0usize);
    let needle = query().to_lowercase();
    let mut records: Vec<_> = rows
        .iter()
        .filter(|row| row.iter().any(|cell| cell.to_lowercase().contains(&needle)))
        .collect();
    if let Some((index, descending)) = sorting() {
        records.sort_by(|a, b| {
            let order = a.get(index).cmp(&b.get(index));
            if descending {
                order.reverse()
            } else {
                order
            }
        });
    }
    let size = page_size.max(1);
    let last = records.len().saturating_sub(1) / size;
    let current = page().min(last);
    let merged = attributes;
    rsx! {
        div {..merged,
            {children}
            input {
                r#type: "search",
                aria_label: "Filter {caption}",
                value: query(),
                oninput: move |e| {
                    query.set(e.value());
                    page.set(0);
                },
            }
            table {
                caption { "{caption}" }
                thead {
                    tr {
                        for (index, column) in columns.iter().enumerate() {
                            th {
                                scope: "col",
                                aria_sort: match sorting() {
                                    Some((i, true)) if i == index => "descending",
                                    Some((i, false)) if i == index => "ascending",
                                    _ => "none",
                                },
                                button {
                                    r#type: "button",
                                    onclick: move |_| {
                                        let descending = sorting() == Some((index, false));
                                        sorting.set(Some((index, descending)));
                                        page.set(0);
                                    },
                                    "{column}"
                                }
                            }
                        }
                    }
                }
                tbody {
                    for row in records.iter().skip(current * size).take(size) {
                        tr {
                            for column in 0..columns.len() {
                                td { {row.get(column).map(String::as_str).unwrap_or_default()} }
                            }
                        }
                    }
                }
            }
            if records.is_empty() {
                p { role: "status", "No results" }
            }
            div {
                button {
                    r#type: "button",
                    disabled: current == 0,
                    onclick: move |_| page.set(current.saturating_sub(1)),
                    "Previous page"
                }
                button {
                    r#type: "button",
                    disabled: current == last,
                    onclick: move |_| page.set((current + 1).min(last)),
                    "Next page"
                }
            }
        }
    }
}
