use sea_orm::FromQueryResult;
use serde::Serialize;

use crate::db::category::Category;

#[derive(Clone, FromQueryResult)]
struct RVBoxRow {
    barcode: String,
    itemcount: i32,
    itembarcode: String,
    descr: String,
    pgrpid: Option<i32>,
    pgrdescr: Option<String>,
    buyprice: i32,
    sellprice: i32,
}

#[derive(Debug, Serialize)]
pub struct RVBox {
    pub barcode: String,
    pub itemcount: i32,
    pub itembarcode: String,
    pub name: String,
    pub category: Category,
    #[serde(rename = "buyPrice")]
    pub buy_price: i32,
    #[serde(rename = "sellPrice")]
    pub sell_price: i32,
}

impl From<RVBoxRow> for RVBox {
    fn from(row: RVBoxRow) -> Self {
        Self {
            barcode: row.barcode,
            itemcount: row.itemcount,
            itembarcode: row.itembarcode,
            name: row.descr,
            category: Category {
                id: row.pgrpid.unwrap_or(0),
                description: row
                    .pgrdescr
                    .unwrap_or("DEFAULT GROUP, NO DEFINITION".to_string()),
            },
            buy_price: row.buyprice,
            sell_price: row.sellprice,
        }
    }
}
