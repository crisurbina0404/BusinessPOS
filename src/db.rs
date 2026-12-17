use crate::domain::{format_cents, CartItem};
use rusqlite::{params, Connection};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DbError {
    Sqlite(rusqlite::Error),
    DuplicateBarcode(String),
    InsufficientStock {
        product_id: i64,
        available: i64,
        requested: i64,
    },
    Io(std::io::Error),
}

impl Display for DbError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "Error de base de datos: {error}"),
            Self::DuplicateBarcode(barcode) => {
                write!(f, "Ya existe un producto con el código {barcode}")
            }
            Self::InsufficientStock {
                product_id,
                available,
                requested,
            } => write!(
                f,
                "Stock insuficiente para el producto {product_id}: hay {available} y se pidieron {requested}"
            ),
            Self::Io(error) => write!(f, "No se pudo guardar el ticket: {error}"),
        }
    }
}

impl Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<std::io::Error> for DbError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Clone, Debug)]
pub struct Product {
    pub id: i64,
    pub barcode: String,
    pub name: String,
    pub price_cents: i64,
    pub stock: i64,
}

#[derive(Clone, Debug)]
pub struct SaleRecord {
    pub id: i64,
    pub receipt_text: String,
    pub receipt_path: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayStats {
    pub cents: i64,
    pub tickets: i64,
    pub units: i64,
}

#[derive(Clone, Debug)]
pub struct SaleSummary {
    pub id: i64,
    pub created_at: String,
    pub payment_method: String,
    pub total_cents: i64,
    pub units: i64,
}

pub struct Database {
    connection: Connection,
    data_dir: PathBuf,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let data_dir = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        std::fs::create_dir_all(&data_dir)?;

        let connection = Connection::open(path)?;
        let mut database = Self {
            connection,
            data_dir,
        };
        database.migrate()?;
        database.seed_sample_products()?;
        Ok(database)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, DbError> {
        let connection = Connection::open_in_memory()?;
        let database = Self {
            connection,
            data_dir: std::env::temp_dir().join("BusinessPOS-tests"),
        };
        database.migrate()?;
        Ok(database)
    }

    pub fn search_products(&self, query: &str) -> Result<Vec<Product>, DbError> {
        let query = query.trim();
        let pattern = if query.is_empty() {
            "%".to_string()
        } else {
            format!("%{}%", query.replace('%', "\\%").replace('_', "\\_"))
        };

        let mut statement = self.connection.prepare(
            "SELECT id, barcode, name, price_cents, stock
             FROM products
             WHERE name LIKE ?1 ESCAPE '\\'
                OR barcode LIKE ?1 ESCAPE '\\'
             ORDER BY name",
        )?;

        let products = statement
            .query_map(params![pattern], |row| {
                Ok(Product {
                    id: row.get(0)?,
                    barcode: row.get(1)?,
                    name: row.get(2)?,
                    price_cents: row.get(3)?,
                    stock: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(products)
    }

    pub fn get_product(&self, id: i64) -> Result<Product, DbError> {
        self.connection
            .query_row(
                "SELECT id, barcode, name, price_cents, stock FROM products WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Product {
                        id: row.get(0)?,
                        barcode: row.get(1)?,
                        name: row.get(2)?,
                        price_cents: row.get(3)?,
                        stock: row.get(4)?,
                    })
                },
            )
            .map_err(DbError::Sqlite)
    }

    pub fn add_product(
        &mut self,
        barcode: &str,
        name: &str,
        price_cents: i64,
        stock: i64,
    ) -> Result<(), DbError> {
        let barcode = barcode.trim();
        let name = name.trim();

        if barcode.is_empty() || name.is_empty() || price_cents < 0 || stock < 0 {
            return Err(DbError::Sqlite(rusqlite::Error::InvalidParameterName(
                "Completa código, nombre, precio y stock".into(),
            )));
        }

        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM products WHERE barcode = ?1)",
            params![barcode],
            |row| row.get(0),
        )?;

        if exists {
            return Err(DbError::DuplicateBarcode(barcode.to_string()));
        }

        self.connection.execute(
            "INSERT INTO products (barcode, name, price_cents, stock) VALUES (?1, ?2, ?3, ?4)",
            params![barcode, name, price_cents, stock],
        )?;
        Ok(())
    }

    pub fn record_sale(
        &mut self,
        items: &[CartItem],
        payment_method: &str,
        tendered_cents: i64,
    ) -> Result<SaleRecord, DbError> {
        if items.is_empty() {
            return Err(DbError::Sqlite(rusqlite::Error::InvalidParameterName(
                "El carrito está vacío".into(),
            )));
        }

        let total_cents: i64 = items
            .iter()
            .map(|item| item.unit_price_cents * item.quantity)
            .sum();
        let change_cents = (tendered_cents - total_cents).max(0);

        let transaction = self.connection.transaction()?;
        let mut stock_statement =
            transaction.prepare("SELECT stock FROM products WHERE id = ?1")?;

        for item in items {
            let available: i64 = stock_statement
                .query_row(params![item.product_id], |row| row.get(0))
                .map_err(|_| DbError::InsufficientStock {
                    product_id: item.product_id,
                    available: 0,
                    requested: item.quantity,
                })?;

            if available < item.quantity {
                return Err(DbError::InsufficientStock {
                    product_id: item.product_id,
                    available,
                    requested: item.quantity,
                });
            }
        }
        drop(stock_statement);

        transaction.execute(
            "INSERT INTO sales (payment_method, total_cents, tendered_cents, change_cents)
             VALUES (?1, ?2, ?3, ?4)",
            params![payment_method, total_cents, tendered_cents, change_cents],
        )?;
        let sale_id = transaction.last_insert_rowid();

        for item in items {
            transaction.execute(
                "UPDATE products SET stock = stock - ?1 WHERE id = ?2",
                params![item.quantity, item.product_id],
            )?;
            transaction.execute(
                "INSERT INTO sale_items
                 (sale_id, product_id, name, unit_price_cents, quantity, subtotal_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    sale_id,
                    item.product_id,
                    item.name,
                    item.unit_price_cents,
                    item.quantity,
                    item.unit_price_cents * item.quantity
                ],
            )?;
        }

        transaction.commit()?;

        let created_at: String = self.connection.query_row(
            "SELECT datetime(created_at, 'localtime') FROM sales WHERE id = ?1",
            params![sale_id],
            |row| row.get(0),
        )?;

        let receipt_text = build_receipt(
            sale_id,
            &created_at,
            items,
            payment_method,
            tendered_cents,
            total_cents,
            change_cents,
            self.get_setting("business_name")?.as_deref().unwrap_or(""),
        );
        let receipt_path = self.write_receipt(sale_id, &receipt_text).ok();

        Ok(SaleRecord {
            id: sale_id,
            receipt_text,
            receipt_path,
        })
    }

    // Local calendar day: created_at is stored in UTC, so convert before comparing.
    pub fn today_stats(&self) -> Result<TodayStats, DbError> {
        let (cents, tickets) = self.connection.query_row(
            "SELECT COALESCE(SUM(total_cents), 0), COUNT(*) FROM sales
             WHERE date(created_at, 'localtime') = date('now', 'localtime')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let units = self.connection.query_row(
            "SELECT COALESCE(SUM(si.quantity), 0)
             FROM sale_items si JOIN sales s ON s.id = si.sale_id
             WHERE date(s.created_at, 'localtime') = date('now', 'localtime')",
            [],
            |row| row.get(0),
        )?;
        Ok(TodayStats {
            cents,
            tickets,
            units,
        })
    }

    pub fn recent_sales(&self, limit: i64) -> Result<Vec<SaleSummary>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT s.id, datetime(s.created_at, 'localtime'), s.payment_method, s.total_cents,
                    COALESCE(SUM(si.quantity), 0)
             FROM sales s
             LEFT JOIN sale_items si ON si.sale_id = s.id
             GROUP BY s.id
             ORDER BY s.id DESC
             LIMIT ?1",
        )?;
        let sales = statement
            .query_map(params![limit], |row| {
                Ok(SaleSummary {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    payment_method: row.get(2)?,
                    total_cents: row.get(3)?,
                    units: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(sales)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, DbError> {
        let mut statement = self
            .connection
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = statement.query(params![key])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get(0)?),
            None => None,
        })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), DbError> {
        if value.is_empty() {
            self.connection
                .execute("DELETE FROM settings WHERE key = ?1", params![key])?;
        } else {
            self.connection.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
        }
        Ok(())
    }

    pub fn product_count(&self) -> Result<i64, DbError> {
        Ok(self
            .connection
            .query_row("SELECT COUNT(*) FROM products", [], |row| row.get(0))?)
    }

    fn migrate(&self) -> Result<(), DbError> {
        self.connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;

             CREATE TABLE IF NOT EXISTS products (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 barcode TEXT NOT NULL UNIQUE,
                 name TEXT NOT NULL,
                 price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
                 stock INTEGER NOT NULL CHECK (stock >= 0),
                 created_at TEXT NOT NULL DEFAULT (datetime('now'))
             );

             CREATE TABLE IF NOT EXISTS sales (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 created_at TEXT NOT NULL DEFAULT (datetime('now')),
                 payment_method TEXT NOT NULL,
                 total_cents INTEGER NOT NULL CHECK (total_cents >= 0),
                 tendered_cents INTEGER NOT NULL DEFAULT 0,
                 change_cents INTEGER NOT NULL DEFAULT 0
             );

             CREATE TABLE IF NOT EXISTS sale_items (
                 sale_id INTEGER NOT NULL,
                 product_id INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 unit_price_cents INTEGER NOT NULL,
                 quantity INTEGER NOT NULL CHECK (quantity > 0),
                 subtotal_cents INTEGER NOT NULL,
                 PRIMARY KEY (sale_id, product_id),
                 FOREIGN KEY (sale_id) REFERENCES sales (id) ON DELETE CASCADE,
                 FOREIGN KEY (product_id) REFERENCES products (id)
             );

             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );

             CREATE INDEX IF NOT EXISTS idx_products_name ON products (name);
             CREATE INDEX IF NOT EXISTS idx_sales_created_at ON sales (created_at);",
        )?;
        Ok(())
    }

    fn seed_sample_products(&mut self) -> Result<(), DbError> {
        let count: i64 = self.product_count()?;
        if count > 0 {
            return Ok(());
        }

        let samples = [
            ("7501000000012", "Agua mineral 600 ml", 150, 48),
            ("7501000000029", "Pan integral", 275, 18),
            ("7501000000036", "Café molido 250 g", 890, 12),
            ("7501000000043", "Jabón de manos 500 ml", 650, 15),
            ("7501000000050", "Lámpara LED E27", 1250, 6),
            ("7501000000067", "Cuaderno A5", 420, 24),
        ];

        for (barcode, name, price, stock) in samples {
            self.connection.execute(
                "INSERT OR IGNORE INTO products (barcode, name, price_cents, stock)
                 VALUES (?1, ?2, ?3, ?4)",
                params![barcode, name, price, stock],
            )?;
        }
        Ok(())
    }

    fn write_receipt(&self, sale_id: i64, receipt_text: &str) -> Result<PathBuf, DbError> {
        let receipts_dir = self.data_dir.join("receipts");
        std::fs::create_dir_all(&receipts_dir)?;
        let path = receipts_dir.join(format!("ticket-{sale_id:06}.txt"));
        std::fs::write(path.clone(), receipt_text)?;
        Ok(path)
    }
}

#[allow(clippy::too_many_arguments)] // campos del ticket armados en un solo lugar
fn build_receipt(
    sale_id: i64,
    created_at: &str,
    items: &[CartItem],
    payment_method: &str,
    tendered_cents: i64,
    total_cents: i64,
    change_cents: i64,
    business_name: &str,
) -> String {
    let mut receipt = String::new();
    receipt.push_str("BusinessPOS\n");
    if !business_name.is_empty() {
        receipt.push_str(business_name);
        receipt.push('\n');
    }
    receipt.push_str(&format!("Ticket #{sale_id:06}\n"));
    receipt.push_str(&format!("Fecha: {created_at}\n"));
    receipt.push_str("--------------------------------\n");

    for item in items {
        receipt.push_str(&format!(
            "{} x {}  {}\n",
            item.quantity,
            item.name,
            format_cents(item.unit_price_cents * item.quantity)
        ));
    }

    receipt.push_str("--------------------------------\n");
    receipt.push_str(&format!("TOTAL {}\n", format_cents(total_cents)));
    receipt.push_str(&format!("Pago: {payment_method}\n"));
    receipt.push_str(&format!("Recibido {}\n", format_cents(tendered_cents)));

    if change_cents > 0 {
        receipt.push_str(&format!("Cambio {}\n", format_cents(change_cents)));
    }

    receipt
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CartItem;

    #[test]
    fn sale_commits_and_decrements_stock() {
        let mut db = Database::open_in_memory().unwrap();
        db.add_product("123", "Producto", 500, 2).unwrap();

        let product = db.search_products("").unwrap().remove(0);
        let item = CartItem {
            product_id: product.id,
            name: product.name.clone(),
            unit_price_cents: 500,
            quantity: 2,
        };

        let sale = db
            .record_sale(std::slice::from_ref(&item), "Efectivo", 1000)
            .unwrap();
        assert_eq!(sale.id, 1);
        assert!(sale.receipt_text.contains("TOTAL 10,00"));
        let local_created_at = &db.recent_sales(1).unwrap()[0].created_at;
        assert!(sale
            .receipt_text
            .contains(&format!("Fecha: {local_created_at}")));
        assert_eq!(db.get_product(product.id).unwrap().stock, 0);
    }

    #[test]
    fn sale_rejects_insufficient_stock() {
        let mut db = Database::open_in_memory().unwrap();
        db.add_product("123", "Producto", 500, 1).unwrap();
        let product = db.search_products("").unwrap().remove(0);
        let item = CartItem {
            product_id: product.id,
            name: product.name,
            unit_price_cents: 500,
            quantity: 2,
        };

        assert!(matches!(
            db.record_sale(std::slice::from_ref(&item), "Efectivo", 1000),
            Err(DbError::InsufficientStock { .. })
        ));
        assert_eq!(db.get_product(product.id).unwrap().stock, 1);
    }

    #[test]
    fn duplicate_barcode_is_rejected() {
        let mut db = Database::open_in_memory().unwrap();
        db.add_product("123", "Producto", 500, 1).unwrap();
        assert!(matches!(
            db.add_product("123", "Otro", 500, 1),
            Err(DbError::DuplicateBarcode(_))
        ));
    }

    #[test]
    fn settings_roundtrip_and_receipt_uses_business_name() {
        let mut db = Database::open_in_memory().unwrap();
        assert_eq!(db.get_setting("business_name").unwrap(), None);

        db.set_setting("business_name", "Bodega Central").unwrap();
        assert_eq!(
            db.get_setting("business_name").unwrap().as_deref(),
            Some("Bodega Central")
        );
        db.add_product("123", "Producto", 500, 3).unwrap();
        let product = db.search_products("").unwrap().remove(0);
        let item = CartItem {
            product_id: product.id,
            name: product.name,
            unit_price_cents: 500,
            quantity: 1,
        };
        let sale = db
            .record_sale(std::slice::from_ref(&item), "Efectivo", 500)
            .unwrap();
        assert!(sale.receipt_text.contains("Bodega Central"));

        db.set_setting("business_name", "").unwrap();
        assert_eq!(db.get_setting("business_name").unwrap(), None);
        let sale = db.record_sale(&[item], "Efectivo", 500).unwrap();
        assert!(!sale.receipt_text.contains("Bodega Central"));
    }

    #[test]
    fn recent_sales_and_today_stats_cover_current_sales() {
        let mut db = Database::open_in_memory().unwrap();
        db.add_product("123", "Uno", 500, 10).unwrap();
        db.add_product("456", "Dos", 250, 10).unwrap();
        let products = db.search_products("").unwrap();

        assert_eq!(
            db.today_stats().unwrap(),
            TodayStats {
                cents: 0,
                tickets: 0,
                units: 0
            }
        );

        let first = CartItem {
            product_id: products[0].id,
            name: products[0].name.clone(),
            unit_price_cents: 500,
            quantity: 2,
        };
        let second = CartItem {
            product_id: products[1].id,
            name: products[1].name.clone(),
            unit_price_cents: 250,
            quantity: 1,
        };
        db.record_sale(&[first], "Efectivo", 1000).unwrap();
        db.record_sale(&[second], "Tarjeta", 250).unwrap();

        assert_eq!(
            db.today_stats().unwrap(),
            TodayStats {
                cents: 1250,
                tickets: 2,
                units: 3
            }
        );

        let sales = db.recent_sales(10).unwrap();
        assert_eq!(sales.len(), 2);
        assert_eq!(sales[0].id, 2);
        assert_eq!(sales[0].payment_method, "Tarjeta");
        assert_eq!(sales[0].total_cents, 250);
        assert_eq!(sales[0].units, 1);
        assert_eq!(sales[0].created_at.len(), 19, "datetime() format");
        assert_eq!(sales[1].id, 1);
        assert_eq!(sales[1].units, 2);
        assert_eq!(db.recent_sales(1).unwrap().len(), 1);
    }
}
