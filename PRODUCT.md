# PRODUCT.md — Alcance de BusinessPOS v0.1.0

## Qué es

Punto de venta de escritorio para **comercio general**, local-first, en Windows 10. Un solo equipo, sin servidor, sin cuenta, sin internet.

## Objetivo de la primera versión: «Base operable»

Flujo completo de venta en un solo rollo:

1. Buscar producto por nombre o código de barras (escáner = teclado).
2. Agregar al carrito, ajustar cantidades, quitar líneas.
3. Cobrar: efectivo (con monto recibido y cálculo de cambio), tarjeta o transferencia (registradas como forma de pago; el cobro con tarjeta se liquida en terminal externo, la app solo lo registra).
4. Confirmar: la venta se guarda en una transacción, el stock se descuenta y se genera el ticket en texto.
5. Alta rápida de producto (nombre, código, precio, stock) desde la misma pantalla.
6. Resumen de ventas del día.
7. Secciones de la interfaz: **Venta**, **Productos** (catálogo local), **Historial** (últimos tickets) y **Configuración** (nombre del negocio y rutas locales). Las tres últimas muestran el panel **Resumen** con las ventas de hoy y el botón «Volver a la venta».
8. Catálogo con miniaturas de inicial por producto (aún no hay fotos).

## Restricciones de diseño

- Optimizado para portátiles modestos: renderizado por software (sin GPU), SQLite local, arranque sin red.
- Un instalador único con todas las dependencias incluidas.
- Sin datos de tarjeta (PAN/CVV) en ninguna parte del sistema.
- Interfaz en español, importes en formato `1.234,56`.

## Fuera de alcance (diferido)

- Impresión física de tickets (hoy: archivo de texto en `%LOCALAPPDATA%\BusinessPOS\receipts`).
- Cobro real con terminal de tarjeta (proveedor externo por definir).
- Requisitos fiscales / formato fiscal del ticket (país por definir).
- Windows 8, multi-moneda, múltiples cajas, usuarios y permisos, inventario de compras, reportes avanzados.
- Sincronización entre equipos.

## Datos semilla

Los 6 productos de ejemplo se insertan solo en una base vacía, para que la primera ejecución muestre algo. Se reemplazan con productos reales desde la app.
