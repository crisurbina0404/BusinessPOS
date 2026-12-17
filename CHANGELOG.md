# Changelog

Todos los cambios notables de BusinessPOS se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [No publicado]

### Por agregar
- Edición y baja lógica de productos, ajustes de stock con motivo y stock mínimo.
- Escaneo con Enter que agrega directo al carrito.
- Devoluciones, corte de caja y reportes por rango de fechas.
- Respaldo y restauración local.

## [0.1.0] - 2026-12-17

Primera versión operable: flujo de venta completo en un solo equipo, local-first.

### Agregado
- Catálogo local con búsqueda por nombre o código y alta rápida de producto.
- Carrito de venta con cantidades, total en centavos, cobro en efectivo (recibido y cambio), tarjeta o transferencia.
- Venta transaccional en SQLite con descuento de stock, ticket en texto e historial reciente.
- Resumen del día (ventas, tickets, artículos) y panel Resumen en Productos, Historial y Configuración.
- Interfaz Slint con renderizado por software: barra lateral azul noche con logos SVG oficiales, iconos, tipografía Inter embebida y diseño adaptable.
- Campos `PosInput` con foco azul propio, placeholder y limpieza de búsqueda.
- Miniaturas de producto por inicial, píldoras de método de pago y estados vacíos.
- Icono de aplicación e instalador (`assets/`, Inno Setup) con el isotipo oficial.
- Pruebas de dominio y de base de datos (9 pruebas).

### Corregido
- El ticket usa la hora local del equipo, igual que el historial.
- Los avisos de stock y de monto insuficiente se limpian al corregir la acción.
- El fondo de los modales absorbe clics para que no lleguen a la pantalla de atrás.
- El punto de «Caja abierta» se muestra en verde.
