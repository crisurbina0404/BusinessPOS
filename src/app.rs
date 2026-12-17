use crate::db::{Database, Product};
use crate::domain::{format_cents, parse_cents, Cart};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

const PAYMENT_METHODS: [&str; 3] = ["Efectivo", "Tarjeta", "Transferencia"];
const HISTORY_LIMIT: i64 = 100;
const MAX_BUSINESS_NAME_CHARS: usize = 60;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;
    let db_path = database_path();
    let database = Database::open(&db_path)?;
    let data = Rc::new(RefCell::new(AppData {
        ui: ui.clone_strong(),
        database,
        cart: Cart::default(),
        query: String::new(),
        data_dir: db_path
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".")),
    }));

    data.borrow_mut().init();

    {
        let data = data.clone();
        ui.on_filter_changed(move |query| data.borrow_mut().set_query(&query));
    }
    {
        let data = data.clone();
        ui.on_add_product(move |id| data.borrow_mut().add_to_cart(id));
    }
    {
        let data = data.clone();
        ui.on_remove_cart_item(move |index| data.borrow_mut().remove_cart_item(index));
    }
    {
        let data = data.clone();
        ui.on_change_quantity(move |index, delta| data.borrow_mut().change_quantity(index, delta));
    }
    {
        let data = data.clone();
        ui.on_clear_cart(move || data.borrow_mut().clear_cart());
    }
    {
        let data = data.clone();
        ui.on_open_payment(move || data.borrow_mut().open_payment());
    }
    {
        let data = data.clone();
        ui.on_select_payment(move |id| data.borrow_mut().select_payment(id));
    }
    {
        let data = data.clone();
        ui.on_set_tendered(move |_| data.borrow_mut().recompute_payment());
    }
    {
        let data = data.clone();
        ui.on_confirm_sale(move || data.borrow_mut().confirm_sale());
    }
    {
        let data = data.clone();
        ui.on_close_modals(move || data.borrow_mut().close_modals());
    }
    {
        let data = data.clone();
        ui.on_new_sale(move || data.borrow_mut().new_sale());
    }
    {
        let data = data.clone();
        ui.on_switch_tab(move |tab| data.borrow_mut().switch_tab(tab));
    }
    {
        let data = data.clone();
        ui.on_open_product_form(move || data.borrow_mut().open_product_form());
    }
    {
        let data = data.clone();
        ui.on_save_product(move |name, barcode, price, stock| {
            data.borrow_mut()
                .save_product(&name, &barcode, &price, &stock)
        });
    }
    {
        let data = data.clone();
        ui.on_close_product_form(move || data.borrow_mut().close_product_form());
    }
    {
        let data = data.clone();
        ui.on_save_settings(move |name| data.borrow_mut().save_settings(&name));
    }

    ui.run()?;
    Ok(())
}

fn database_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("BusinessPOS").join("businesspos.db")
}

/// SQLite `datetime(..., 'localtime')` ("YYYY-MM-DD HH:MM:SS") -> "DD/MM/YYYY · HH:MM".
fn format_sale_datetime(sqlite_datetime: &str) -> String {
    let bytes = sqlite_datetime.as_bytes();
    if bytes.len() >= 16 && bytes[4] == b'-' && bytes[7] == b'-' && bytes[10] == b' ' {
        format!(
            "{}/{}/{} · {}",
            &sqlite_datetime[8..10],
            &sqlite_datetime[5..7],
            &sqlite_datetime[0..4],
            &sqlite_datetime[11..16]
        )
    } else {
        sqlite_datetime.to_string()
    }
}

fn plural(count: i64, singular: &str, plural: &str) -> String {
    if count == 1 {
        singular.to_string()
    } else {
        format!("{count} {plural}")
    }
}

struct AppData {
    ui: AppWindow,
    database: Database,
    cart: Cart,
    query: String,
    data_dir: PathBuf,
}

impl AppData {
    fn init(&mut self) {
        self.ui.set_version_label(env!("CARGO_PKG_VERSION").into());
        let dir = self.data_dir.display();
        self.ui
            .set_db_path_label(format!("{dir}\\businesspos.db").into());
        self.ui
            .set_receipts_path_label(format!("{dir}\\receipts").into());

        let business_name = self
            .database
            .get_setting("business_name")
            .ok()
            .flatten()
            .unwrap_or_default();
        self.apply_business_name(&business_name);

        self.refresh_all();
    }

    fn refresh_all(&mut self) {
        self.refresh_products();
        self.refresh_catalog();
        self.refresh_cart();
        self.refresh_today();
        self.refresh_history();
    }

    fn refresh_products(&mut self) {
        match self.database.search_products(&self.query) {
            Ok(products) => {
                let rows = self.product_rows(&products);
                self.ui.set_no_products(rows.is_empty());
                self.ui.set_products(ModelRc::new(VecModel::from(rows)));
            }
            Err(error) => self.ui.set_status_label(error.to_string().into()),
        }
    }

    fn refresh_catalog(&mut self) {
        match self.database.search_products("") {
            Ok(products) => {
                let count = products.len();
                let rows = self.product_rows(&products);
                self.ui.set_no_catalog(rows.is_empty());
                self.ui
                    .set_catalog_subtitle(format!("{count} en el catálogo local").into());
                self.ui.set_products_count_label(count.to_string().into());
                self.ui.set_catalog(ModelRc::new(VecModel::from(rows)));
            }
            Err(error) => self.ui.set_status_label(error.to_string().into()),
        }
    }

    fn product_rows(&self, products: &[Product]) -> Vec<ProductRow> {
        products
            .iter()
            .map(|product| {
                let in_cart: i64 = self
                    .cart
                    .items
                    .iter()
                    .find(|item| item.product_id == product.id)
                    .map_or(0, |item| item.quantity);
                let initial = product
                    .name
                    .trim()
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().collect::<String>())
                    .unwrap_or_else(|| "?".to_string());
                ProductRow {
                    id: product.id as i32,
                    name: product.name.clone().into(),
                    barcode: product.barcode.clone().into(),
                    price: format_cents(product.price_cents).into(),
                    stock: product.stock as i32,
                    stock_label: if product.stock <= 0 {
                        "Sin stock".to_string()
                    } else {
                        format!("Stock: {}", product.stock)
                    }
                    .into(),
                    can_add: product.stock > in_cart,
                    initial: initial.into(),
                    tone: product.id.rem_euclid(5) as i32,
                }
            })
            .collect()
    }

    fn refresh_cart(&mut self) {
        let rows: Vec<CartRow> = self
            .cart
            .items
            .iter()
            .map(|item| {
                let stock = self
                    .database
                    .get_product(item.product_id)
                    .map_or(0, |product| product.stock);
                CartRow {
                    product_id: item.product_id as i32,
                    name: item.name.clone().into(),
                    quantity: item.quantity as i32,
                    price_label: format!("{} c/u", format_cents(item.unit_price_cents)).into(),
                    line_total: format_cents(item.unit_price_cents * item.quantity).into(),
                    can_increase: item.quantity < stock,
                }
            })
            .collect();

        let count = self.cart.item_count();
        self.ui.set_no_cart(rows.is_empty());
        self.ui.set_cart(ModelRc::new(VecModel::from(rows)));
        self.ui
            .set_total_label(format_cents(self.cart.total_cents()).into());
        self.ui
            .set_item_count_label(plural(count, "1 artículo", "artículos").into());
        self.ui.set_can_checkout(count > 0);
    }

    fn refresh_today(&mut self) {
        match self.database.today_stats() {
            Ok(stats) => {
                self.ui.set_today_label(format_cents(stats.cents).into());
                self.ui
                    .set_today_tickets_label(stats.tickets.to_string().into());
                self.ui
                    .set_today_units_label(stats.units.to_string().into());
                self.ui.set_today_caption(
                    if stats.tickets == 0 {
                        "Aún no hay ventas hoy".to_string()
                    } else {
                        plural(
                            stats.tickets,
                            "1 ticket emitido hoy",
                            "tickets emitidos hoy",
                        )
                    }
                    .into(),
                );
            }
            Err(error) => self.ui.set_status_label(error.to_string().into()),
        }
    }

    fn refresh_history(&mut self) {
        match self.database.recent_sales(HISTORY_LIMIT) {
            Ok(sales) => {
                let rows: Vec<SaleRow> = sales
                    .iter()
                    .map(|sale| SaleRow {
                        number: format!("#{:06}", sale.id).into(),
                        when: format_sale_datetime(&sale.created_at).into(),
                        method: sale.payment_method.clone().into(),
                        method_tone: match sale.payment_method.as_str() {
                            "Efectivo" => 0,
                            "Tarjeta" => 1,
                            _ => 2,
                        },
                        items: plural(sale.units, "1 artículo", "artículos").into(),
                        total: format_cents(sale.total_cents).into(),
                    })
                    .collect();
                self.ui.set_no_history(rows.is_empty());
                self.ui.set_history(ModelRc::new(VecModel::from(rows)));
            }
            Err(error) => self.ui.set_status_label(error.to_string().into()),
        }
    }

    fn apply_business_name(&mut self, name: &str) {
        let subtitle = if name.is_empty() { "Caja local" } else { name };
        self.ui.set_business_name(name.into());
        self.ui.set_business_subtitle(subtitle.into());
    }

    fn switch_tab(&mut self, tab: i32) {
        let tab = tab.clamp(0, 3);
        self.ui.set_current_tab(tab);
        self.ui.set_notice_label("".into());
        self.ui.set_settings_notice("".into());
        self.ui.set_settings_error(false);

        match tab {
            0 => {
                self.refresh_cart();
                self.refresh_products();
            }
            1 => {
                self.refresh_catalog();
                self.refresh_products();
            }
            2 => self.refresh_history(),
            3 => self.ui.set_settings_name(self.ui.get_business_name()),
            _ => {}
        }
        self.refresh_today();
    }

    fn save_settings(&mut self, name: &str) {
        let name = name.trim();
        if name.chars().count() > MAX_BUSINESS_NAME_CHARS {
            self.ui.set_settings_error(true);
            self.ui.set_settings_notice(
                format!("Usa como máximo {MAX_BUSINESS_NAME_CHARS} caracteres").into(),
            );
            return;
        }

        match self.database.set_setting("business_name", name) {
            Ok(()) => {
                self.apply_business_name(name);
                self.ui.set_settings_name(name.into());
                self.ui.set_settings_error(false);
                self.ui.set_settings_notice("Cambios guardados".into());
            }
            Err(error) => {
                self.ui.set_settings_error(true);
                self.ui.set_settings_notice(error.to_string().into());
            }
        }
    }

    fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.refresh_products();
    }

    fn add_to_cart(&mut self, id: i32) {
        let product = match self.database.get_product(id as i64) {
            Ok(product) => product,
            Err(error) => {
                self.ui.set_notice_label(error.to_string().into());
                return;
            }
        };

        let in_cart: i64 = self
            .cart
            .items
            .iter()
            .find(|item| item.product_id == product.id)
            .map_or(0, |item| item.quantity);

        if product.stock <= in_cart {
            self.ui
                .set_notice_label("No queda más stock de este producto".into());
            return;
        }

        self.cart.add(product.id, product.name, product.price_cents);
        self.ui.set_notice_label("".into());
        self.refresh_cart();
        self.refresh_products();
    }

    fn remove_cart_item(&mut self, index: i32) {
        self.cart.remove(index as usize);
        self.ui.set_notice_label("".into());
        self.refresh_cart();
        self.refresh_products();
    }

    fn change_quantity(&mut self, index: i32, delta: i32) {
        let _ = self.cart.change_quantity(index as usize, delta as i64);
        self.ui.set_notice_label("".into());
        self.refresh_cart();
        self.refresh_products();
    }

    fn clear_cart(&mut self) {
        self.cart.clear();
        self.ui.set_notice_label("".into());
        self.refresh_cart();
        self.refresh_products();
    }

    fn open_payment(&mut self) {
        if self.cart.item_count() == 0 {
            return;
        }

        let total = self.cart.total_cents();
        self.ui.set_payment_id(0);
        self.ui.set_is_cash(true);
        self.ui.set_tendered_text(format_cents(total).into());
        self.ui.set_payment_error_label("".into());
        self.ui.set_show_payment(true);
        self.recompute_payment();
    }

    fn select_payment(&mut self, id: i32) {
        self.ui.set_payment_id(id.clamp(0, 2));
        self.ui.set_is_cash(id == 0);
        self.recompute_payment();
    }

    fn recompute_payment(&mut self) {
        let total = self.cart.total_cents();
        self.ui.set_payment_error_label("".into());

        if !self.ui.get_is_cash() {
            self.ui.set_change_label(format_cents(0).into());
            self.ui.set_can_confirm(self.cart.item_count() > 0);
            return;
        }

        let tendered = parse_cents(&self.ui.get_tendered_text()).unwrap_or(0);
        self.ui
            .set_change_label(format_cents((tendered - total).max(0)).into());
        self.ui
            .set_can_confirm(tendered >= total && self.cart.item_count() > 0);
    }

    fn confirm_sale(&mut self) {
        let total = self.cart.total_cents();
        if total <= 0 {
            return;
        }

        let method = PAYMENT_METHODS[self.ui.get_payment_id().clamp(0, 2) as usize];
        let tendered = if self.ui.get_is_cash() {
            match parse_cents(&self.ui.get_tendered_text()) {
                Some(value) if value >= total => value,
                _ => {
                    self.ui
                        .set_payment_error_label("El monto recibido es menor que el total".into());
                    return;
                }
            }
        } else {
            total
        };

        match self
            .database
            .record_sale(&self.cart.items, method, tendered)
        {
            Ok(sale) => {
                self.cart.clear();
                self.ui.set_show_payment(false);
                self.ui.set_show_success(true);
                self.ui
                    .set_success_title(format!("Ticket #{:06} registrado", sale.id).into());
                self.ui
                    .set_success_detail(format!("Total {}", format_cents(total)).into());
                self.ui.set_success_path_label(
                    sale.receipt_path
                        .map(|path| path.display().to_string())
                        .unwrap_or_else(|| "Ticket guardado solo en la base de datos".into())
                        .into(),
                );
                self.ui.set_success_receipt(sale.receipt_text.into());
                self.refresh_products();
                self.refresh_catalog();
                self.refresh_cart();
                self.refresh_today();
                self.refresh_history();
            }
            Err(error) => self.ui.set_payment_error_label(error.to_string().into()),
        }
    }

    fn close_modals(&mut self) {
        self.ui.set_show_payment(false);
        self.ui.set_show_success(false);
        self.ui.set_show_product_form(false);
    }

    fn new_sale(&mut self) {
        self.close_modals();
        self.cart.clear();
        self.ui.set_notice_label("".into());
        self.refresh_cart();
        self.refresh_products();
    }

    fn open_product_form(&mut self) {
        self.ui.set_new_name("".into());
        self.ui.set_new_barcode("".into());
        self.ui.set_new_price("".into());
        self.ui.set_new_stock("".into());
        self.ui.set_product_form_error("".into());
        self.ui.set_show_product_form(true);
    }

    fn close_product_form(&mut self) {
        self.ui.set_show_product_form(false);
    }

    fn save_product(&mut self, name: &str, barcode: &str, price: &str, stock: &str) {
        if name.trim().is_empty() || barcode.trim().is_empty() {
            self.ui
                .set_product_form_error("Completa al menos el nombre y el código".into());
            return;
        }

        let price_cents = match parse_cents(price) {
            Some(cents) if cents >= 0 => cents,
            _ => {
                self.ui
                    .set_product_form_error("Precio no válido, usa por ejemplo 12,50".into());
                return;
            }
        };

        let stock_units: i64 = match stock.trim().parse() {
            Ok(units) if units >= 0 => units,
            _ => {
                self.ui
                    .set_product_form_error("Stock no válido, usa un número entero".into());
                return;
            }
        };

        match self
            .database
            .add_product(barcode, name, price_cents, stock_units)
        {
            Ok(()) => {
                self.ui.set_show_product_form(false);
                self.ui.set_notice_label("Producto guardado".into());
                self.refresh_catalog();
                self.refresh_products();
            }
            Err(error) => self.ui.set_product_form_error(error.to_string().into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sale_datetime_for_display() {
        assert_eq!(
            format_sale_datetime("2026-12-16 14:05:09"),
            "16/12/2026 · 14:05"
        );
        assert_eq!(format_sale_datetime("inesperado"), "inesperado");
    }
}
