//! The bundled item table (`data/items.json`, made by `tools/import-items.py`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    /// English name; empty when the game has none.
    pub name: String,
    pub category: String,
    pub sub_category: String,
    pub weight: f64,
    pub price: f64,
    pub dlc: String,
    /// A new item's stored condition (the table's HP × 10); `None` when it has no HP.
    pub full: Option<i64>,
    /// Condition is durability (tools, clothes) rather than a fixed value.
    pub durability: bool,
    pub freshness: bool,
}

/// One row of items.json: id, name, category, subCategory, weight, price, dlc, full, flags.
type RawItem = (String, String, String, String, f64, f64, String, i64, u8);

#[derive(Deserialize)]
struct Raw {
    items: Vec<RawItem>,
}

pub struct Catalog {
    pub items: Vec<CatalogItem>,
    by_id: HashMap<String, usize>,
}

impl Catalog {
    pub fn get(&self, id: &str) -> Option<&CatalogItem> {
        self.by_id.get(id).map(|&i| &self.items[i])
    }
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let raw: Raw = serde_json::from_str(include_str!("../data/items.json")).expect("bundled items.json is valid");
    let items: Vec<CatalogItem> = raw
        .items
        .into_iter()
        .map(|(id, name, category, sub_category, weight, price, dlc, full, flags)| CatalogItem {
            id,
            name,
            category,
            sub_category,
            weight,
            price,
            dlc,
            full: (full > 0).then_some(full),
            durability: flags & 1 != 0,
            freshness: flags & 2 != 0,
        })
        .collect();
    let by_id = items.iter().enumerate().map(|(i, it)| (it.id.clone(), i)).collect();
    Catalog { items, by_id }
});

pub fn catalog() -> &'static Catalog {
    &CATALOG
}

/// The game's English name, or the id spelled out when the table has none.
pub fn display_name(id: &str) -> String {
    match catalog().get(id) {
        Some(c) if !c.name.is_empty() => c.name.clone(),
        _ => crate::session::pretty(id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads() {
        let c = catalog();
        assert!(c.items.len() > 500);
        let axe = c.get("BronzeAxe").unwrap();
        assert_eq!(axe.full, Some(5000));
        assert!(axe.durability);
        assert_eq!(c.get("StoneArrow").unwrap().full, Some(30));
        assert_eq!(display_name("Rock"), "Stone");
        assert_eq!(display_name("NotAnItem_X"), "Not an item x");
    }
}
