# BusinessPOS

Punto de venta de escritorio para comercio general, **local-first** y pensado para Windows 10. Sin servidor, sin cuenta y sin internet: todo vive en el equipo.

[![CI](https://github.com/crisurbina0404/BusinessPOS/actions/workflows/ci.yml/badge.svg)](https://github.com/crisurbina0404/BusinessPOS/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/crisurbina0404/BusinessPOS?display_name=tag)](https://github.com/crisurbina0404/BusinessPOS/releases/latest)
![Windows 10](https://img.shields.io/badge/Windows%2010-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white)
![Slint](https://img.shields.io/badge/Slint-1.19-1d4ed8)
![SQLite](https://img.shields.io/badge/SQLite-embebido-003B57?logo=sqlite&logoColor=white)
![Licencia MIT](https://img.shields.io/badge/licencia-MIT-green)

| Venta | Resumen |
| --- | --- |
| ![Pantalla de Venta con catálogo y carrito](docs/screenshots/venta.png) | ![Catálogo y panel Resumen](docs/screenshots/resumen.png) |

## Funcionalidades

- **Venta rápida**: búsqueda en vivo por nombre o código de barras (el escáner USB funciona como teclado), catálogo con stock y carrito con cantidades.
- **Cobro**: efectivo con monto recibido y cambio, tarjeta o transferencia (registradas; el cobro con tarjeta se liquida en terminal externa).
- **Stock automático**: cada venta se guarda en una transacción SQLite, descuenta stock y valida existencias antes de confirmar.
- **Ticket**: se guarda en texto y se muestra en el modal de éxito; incluye nombre del negocio y fecha/hora local.
- **Alta rápida de producto** desde la pantalla de Venta.
- **Historial reciente** con número de ticket, fecha, método de pago, artículos y total.
- **Resumen del día**: ventas, tickets y artículos vendidos, visible también en Productos, Historial y Configuración.
- **Configuración**: nombre del negocio (encabeza cada ticket) y ubicación de los datos locales.

Capturas de la interfaz: [`docs/screenshots/`](docs/screenshots/). Sistema visual y decisiones de diseño: [`DESIGN.md`](DESIGN.md). Alcance y límites: [`PRODUCT.md`](PRODUCT.md).

## Tecnología

| Capa | Herramienta |
| --- | --- |
| Lenguaje | Rust (`stable-x86_64-pc-windows-gnu`) |
| Interfaz | Slint 1.19 con renderizado por software |
| Datos | SQLite embebido vía `rusqlite` (bundled) |
| Dinero | Enteros en centavos (`i64`), formato `1.234,56` |
| Tipografía | Inter embebida (OFL) |
| Instalador | Inno Setup, un único `.exe` por usuario |

Restricciones de diseño: bajo consumo de recursos, arranque sin red, sin datos de tarjeta (PAN/CVV) y sin dependencias externas en tiempo de ejecución.

## Requisitos de compilación

- Rust stable (`stable-x86_64-pc-windows-gnu`, fijado en `rust-toolchain.toml`; no requiere Visual Studio).
- Un toolchain MinGW-w64 con `gcc`, `ld`, `dlltool` y `windres` en el `PATH`. En Windows:

  ```
  winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT
  ```

- `dlltool` también vive en el toolchain de Rust:
  `%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained`

  Si `cargo` falla con `error calling dlltool 'dlltool.exe': program not found`, agrega esa carpeta (y la `bin` de MinGW) al `PATH` de la sesión. `windres` se usa en `build.rs` para incrustar el icono en el ejecutable.

Componentes de Rust recomendados para los controles de calidad:

```
rustup component add rustfmt clippy --toolchain stable-x86_64-pc-windows-gnu
```

## Compilar, ejecutar y probar

```
cargo run                    # ejecuta la app (perfil debug)
cargo test                   # pruebas de dominio y base de datos
cargo fmt --all -- --check   # formato
cargo clippy --all-targets -- -D warnings
cargo build --release        # binario optimizado
```

## Instalador

Descarga la última versión desde [GitHub Releases](https://github.com/crisurbina0404/BusinessPOS/releases/latest).

Con [Inno Setup 6](https://jrsoftware.org/isinfo.php) instalado (`winget install -e --id JRSoftware.InnoSetup`) para generarlo localmente:

```
cargo build --release
iscc installer\BusinessPOS.iss
```

Genera un único `installer\dist\BusinessPOS-Setup.exe` (instalación por usuario en `%LOCALAPPDATA%\Programs\BusinessPOS`, sin permisos de administrador). No incluye drivers de hardware: impresoras y escáneres se agregan cuando se especifiquen.

## Datos

- Base de datos: `%LOCALAPPDATA%\BusinessPOS\businesspos.db`
- Tickets: `%LOCALAPPDATA%\BusinessPOS\receipts\ticket-NNNNNN.txt`
- El nombre del negocio (Configuración) y las ventas se guardan solo en la base local; el nombre encabeza cada ticket.

Los productos de ejemplo se insertan solo si la tabla está vacía; se reemplazan creando productos reales desde la app.

## Estructura del repositorio

- `src/domain.rs` — dinero en centavos, carrito, parseo y formato (con pruebas).
- `src/db.rs` — esquema SQLite, búsqueda, venta transaccional con descuento de stock, ticket y ajustes (con pruebas).
- `src/app.rs` — puentes Slint ⇄ dominio/SQLite.
- `src/main.rs` — punto de entrada.
- `ui/app.slint` — interfaz completa (barra lateral Venta/Productos/Historial/Configuración, catálogo, carrito, Resumen, cobro, ticket y alta de producto).
- `ui/fonts/` — Inter embebida (licencia OFL).
- `Logo/` — logos SVG oficiales.
- `assets/` — icono de la aplicación (`.ico`, `.rc` y PNG para la ventana).
- `installer/` — script de Inno Setup.
- `docs/screenshots/` — capturas usadas en la documentación.
- `.github/workflows/` — integración continua y publicación de releases.
- `DESIGN.md` — sistema visual. `PRODUCT.md` — alcance y fuera de alcance. `CHANGELOG.md` — historial de versiones. `CONTRIBUTING.md` — flujo de trabajo.

## Flujo de desarrollo

- `main` siempre compilando y con pruebas en verde; ramas cortas `feat/…`, `fix/…`, `docs/…`, `chore/…`.
- Commits con [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/) y Pull Requests con squash merge.
- **CI** (`.github/workflows/ci.yml`): formato, Clippy con `-D warnings`, pruebas y build release en Windows.
- **Release** (`.github/workflows/release.yml`): al empujar un tag `vX.Y.Z` valida que coincida con `Cargo.toml` e `installer/BusinessPOS.iss`, compila, genera el instalador y lo publica en GitHub Releases.
- **Dependabot** semanal para Cargo y GitHub Actions.
- Versión y cambios se actualizan juntos según [`CONTRIBUTING.md`](CONTRIBUTING.md); el detalle está en [`CHANGELOG.md`](CHANGELOG.md).

## Licencia

[MIT](LICENSE) © 2026 Cristhian Urbina.
