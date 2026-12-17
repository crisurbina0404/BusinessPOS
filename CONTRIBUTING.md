# Guía de contribución

## Flujo de trabajo

El proyecto usa **trunk-based development**: `main` siempre debe quedar compilando y con pruebas en verde.

1. Crea una rama corta desde `main` con prefijo según el tipo de cambio:
   - `feat/…` funcionalidad nueva
   - `fix/…` corrección de errores
   - `refactor/…` cambio interno sin alterar comportamiento
   - `docs/…`, `chore/…`, `test/…` para el resto
2. Haz commits pequeños con [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/):
   `feat: agrega devoluciones parciales`, `fix: limita cantidad al stock disponible`.
3. Antes de subir, ejecuta los mismos controles que el CI (ver abajo).
4. Abre un Pull Request hacia `main`, con resumen del cambio y cómo se probó. Si incluye UI, adjunta captura.
5. Se integra con **squash merge** para mantener un historial lineal y legible; borra la rama después.

## Controles locales

Con el toolchain y MinGW configurados según el README:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

## Convenciones

- Código y documentación en español (nombres de dominio, mensajes de interfaz y README); términos técnicos en su forma habitual.
- Dinero siempre en centavos enteros (`i64`); nunca en punto flotante.
- Los importes visibles usan formato `1.234,56`.
- No se almacenan datos de tarjeta (PAN/CVV) en ninguna parte.
- Los cambios de esquema SQLite deben ser compatibles con bases existentes (migraciones incrementales).
- Toda lógica nueva no trivial (cálculos, validaciones, transacciones) debe incluir una prueba.

## Versionado y publicación

- El proyecto sigue **SemVer**: `MAJOR.MINOR.PATCH`.
- La versión se actualiza en `Cargo.toml`, `Cargo.lock` y `installer/BusinessPOS.iss`.
- Se actualiza `CHANGELOG.md` en el mismo PR.
- Para publicar: se crea un tag anotado `vX.Y.Z` sobre `main` y se empuja:

  ```powershell
  git tag -a v0.2.0 -m "BusinessPOS v0.2.0"
  git push origin v0.2.0
  ```

- El workflow de release valida que el tag coincida con la versión, compila, genera el instalador y publica el artefacto en GitHub Releases.
