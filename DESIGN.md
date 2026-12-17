# DESIGN.md — Sistema visual de BusinessPOS

Dirección: **slate-dashboard** con identidad de marca propia: barra lateral azul noche, lienzo claro, tarjetas blancas con hairlines de 1 px, acento azul `#1d4ed8`, tipografía **Inter** embebida y logos SVG oficiales de `Logo/`.

## Marca

- Logo horizontal blanco (`Logo/BusinessPOS-logo-horizontal-blanco.svg`, 176×26) en la cabecera de la barra lateral expandida.
- Isotipo (`Logo/BusinessPOS-isotipo.svg`) sobre un azulejo blanco redondeado de 42×42 en la barra lateral compacta.
- El logotipo no se recrea con texto ni trazos: siempre es el SVG suministrado.
- Icono de la aplicación (`assets/businesspos.ico`, incrustado en el exe y en el instalador; `assets/app-icon.png` para la ventana): el isotipo sobre un azulejo blanco redondeado con borde `#e2e8f0`, igual que en la barra lateral compacta.

## Paleta

| Uso | Hex |
|---|---|
| Barra lateral (navy) | `#0f172a` |
| Fondo de área de trabajo | `#f6f7f9` |
| Superficie de tarjetas, riel derecho, modales y campos | `#ffffff` |
| Acento (botón primario, ítem activo, logo, panel Total) | `#1d4ed8` |
| Acento hover / presionado | `#1e40af` / `#1e3a8a` |
| Borde de tarjeta, botón y fila | `#e2e8f0` (separadores internos `#eef2f6`) |
| Borde de campo y borde en hover | `#cbd5e1` |
| Texto principal | `#0f172a` |
| Texto secundario y etiquetas | `#64748b` / `#475569` |
| Texto atenuado y placeholder | `#94a3b8` |
| Texto sobre acento | `#ffffff` (`#bfdbfe` en subtítulos sobre azul) |
| Hover de fila / botón tonal | `#f8fafc` / `#f1f5f9` |
| Tarjeta destacada «Ventas de hoy» | fondo `#eff6ff`, borde `#bfdbfe`, cifra `#1d4ed8` |
| Texto sobre la barra lateral | activo `#ffffff`; inactivo `#94a3b8` / `#cbd5e1`; hover `#ffffff14` |
| Formas decorativas de la barra lateral | `#1d4ed8` (16–24 %), `#3b82f6` (12 %) |
| Fondo de modal (scrim) | `#0f172a80` |
| Éxito / punto de «Caja abierta» | `#15803d` |
| Error | `#dc2626` |
| Tonos de miniaturas y píldoras de método | `#eff6ff`, `#f1f5f9`, `#e0e7ff`, `#e0f2fe`, `#ede9fe` |

Regla: **sin gradientes ni sombras**; la jerarquía se construye con superficies, hairlines de 1 px y el acento azul reservado a acciones primarias, selección y cifras clave.

## Tipografía

- **Inter** embebida en `ui/fonts/` (`Inter-Regular`, `Medium`, `SemiBold`, `Bold`, licencia OFL en `Inter-LICENSE.txt`), importada en `ui/app.slint`. Se usa en toda la interfaz (`font-family: "Inter"`), sin depender de fuentes del sistema.
- Títulos de pantalla (Venta, Productos, Historial de ventas, Configuración) 28 px / 700; títulos de panel y modales 20–24 px / 700; total protagonista de «Cobrar venta» 36 px / 700.
- Cuerpo 13–15 px (filas de producto: nombre 14–15 px / 600, código de barras 12 px, precio 15 px / 700); etiquetas 11–12 px / 600; texto auxiliar 10–11 px.
- La vista previa del ticket en el modal de éxito usa **Consolas** (monoespaciado).
- Los importes siempre con formato `1.234,56` (punto de millar, coma decimal).

## Forma y espaciado

- Radio: botones 8 px, campos 8 px, miniaturas 10 px, tarjetas y filas 10–12 px, modales 14 px, píldoras 6 px.
- Borde: 1 px `#e2e8f0` en tarjetas, riel derecho y botones no primarios; `#cbd5e1` en hover y campos en reposo; `#1d4ed8` en campo enfocado.
- Retícula: barra lateral 216 px ↔ **riel de iconos de 78 px**; riel derecho 380 px ↔ 316 px; centro flexible. Ventana preferida 1320×690, mínima 960×620.
- Puntos de quiebre: con ancho lógico < 1180 px la barra lateral pasa a riel compacto (iconos + etiqueta corta: Venta, Productos, Historial, Ajustes) y el riel derecho se estrecha; todo el contenido scrollea, sin solaparse.
- Padding de área de trabajo 22 px (18 px en compacto); riel derecho 24–26 px; modales 22–24 px.
- La barra lateral muestra marca, navegación, nombre del negocio (o «Caja local»), estado «Sin conexión» y versión; el riel compacto conserva logo, iconos, indicador de estado y `v0.1.0`.

## Componentes

- **PosButton**: primario (relleno `#1d4ed8`, texto blanco), secundario (blanco con hairline, texto azul), tonal/seleccionado, fantasma (Cancelar), oscuro (navegación) y deshabilitado (opacidad 0.45). Foco por teclado acepta Espacio/Enter.
- **PosInput**: campo de texto propio (Rectangle + `TextInput` + placeholder superpuesto + botón X opcional para limpiar). Borde gris → azul `#1d4ed8` con foco; selección azul; escritura Inter. Sustituye al `LineEdit` nativo, cuyo subrayado de foco usa el color de acento de Windows y rompe la identidad.
- **NavItem**: ítem de navegación con icono SVG (`Icons.cart`, `package`, `receipt`, `sliders`); activo en azul redondeado con texto blanco; inactivo gris claro sobre navy.
- **ProductThumb**: miniatura de 42×42 con inicial del producto y tono de color estable por `product.id` (sustituye a fotos, que aún no existen).
- **MethodPill**: píldora de forma de pago (Efectivo gris, Tarjeta azul claro, Transferencia índigo).
- **IconBadge**: insignia circular para estados vacíos y confirmaciones.

## Pantallas y riel derecho

- **Venta**: búsqueda con filtro en vivo (escribir o escanear; Enter mantiene el filtro) + botón «Nuevo producto»; tarjeta «Catálogo» con filas escaneables (miniatura, nombre, código, precio y stock a la derecha, botón Agregar; clic en fila agrega). El riel derecho muestra **Carrito**: líneas con cantidad ±, Quitar, total en panel azul, Vaciar y Cobrar.
- **Productos**: catálogo local completo con contador y alta de producto.
- **Historial de ventas**: últimos 100 tickets con número, fecha/hora local, método, artículos y total.
- **Configuración**: nombre del negocio (se guarda y aparece en el encabezado de cada ticket) y datos de almacenamiento local.
- **Resumen** (riel derecho en Productos, Historial y Configuración): «Ventas de hoy» destacada en azul claro, tarjetas de Tickets y Artículos, estado de la caja y botón azul prominente **«Volver a la venta»**.
- **Modales**: cobro (monto recibido y cambio en efectivo; nota informativa para tarjeta/transferencia), ticket registrado con vista previa y alta de producto. El scrim absorbe los clics para que no lleguen a la pantalla de abajo.

## Interacción y movimiento

- Hover en filas de producto (`#f8fafc`) y botones (120 ms); clic en fila o en Agregar añade al carrito.
- Selección (pestaña activa, forma de pago): relleno azul completo.
- Estados deshabilitados: opacidad 0.45–0.5 (p. ej. Cobrar con carrito vacío, Agregar sin stock disponible, Confirmar venta con monto insuficiente).
- Animaciones cortas (100–160 ms) solo en color, opacidad y fundido de entrada de pestañas (140 ms) y modales (160 ms); sin desplazamientos, rebotes ni bucles.

## Accesibilidad

- Contraste ≥ 4.5:1 en texto principal, secundario y blanco sobre azul.
- Tamaño mínimo de toque 40 px (botones de fila 35–40 px con padding, cantidad ±32 px con separación).
- Sin color como único indicador: stock, errores y avisos llevan texto explícito; los campos muestran borde azul además del foco.
