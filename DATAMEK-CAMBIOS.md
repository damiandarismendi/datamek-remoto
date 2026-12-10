# DATAMEK Remoto — cambios respecto de RustDesk

**DATAMEK Remoto** es una versión de [RustDesk](https://github.com/rustdesk/rustdesk) con la marca de
DATAMEK y su servidor propio, preconfigurada para el soporte técnico de DATAMEK a sus clientes.

- **Licencia:** AGPL-3.0, igual que RustDesk (ver `LICENCE`). Este repositorio es público para cumplirla:
  contiene el código **exacto** de cada versión que DATAMEK entrega.
- **Basado en:** RustDesk **1.5.3** (etiqueta `1.5.3`, commit `95cca3f`).
- **Copyright original:** © Purslane Tech Pte. Ltd. y colaboradores de RustDesk.

## Lista de cambios (mínimos, para facilitar las actualizaciones)

| Archivo | Cambio |
|---|---|
| `src/datamek.rs` (nuevo) | Nombre `DATAMEK-Remoto`; servidor y clave pública fijos al compilar (`DATAMEK_SERVIDOR`, `DATAMEK_CLAVE`); oculta los ajustes de servidor, proxy y websocket; **sin cuentas ni libreta en la nube** (`disable-account`) y **sin la API de la versión paga** (`register-device=N`, no hay llamadas al puerto 21114). |
| `src/lib.rs` | Declara el módulo `datamek` (1 línea). |
| `src/common.rs` | Llama a `datamek::aplicar()` al inicio de `load_custom_client` y `read_custom_client` (2 líneas). |
| `res/*`, `flutter/assets/icon.*`, `flutter/assets/logo*.png`, `flutter/windows/runner/resources/app_icon.ico` | Íconos y logo DATAMEK (generados con `datamek/generar-marca.mjs` desde `datamek/marca/`). |
| `flutter/windows/runner/Runner.rc`, `libs/portable/Cargo.toml` | Datos del ejecutable: DATAMEK Remoto, con el aviso de copyright de RustDesk. |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | "Acerca de": título DATAMEK Remoto, enlace al código fuente (AGPL) y a datamek.com.ar; se mantiene el copyright de RustDesk. |
| `.github/workflows/datamek-windows.yml` (nuevo) | Compilación solo para Windows x64. |
| `.github/workflows/datamek-android.yml` (nuevo) | Compilación Android arm64 (firma DATAMEK si existen los secretos `ANDROID_FIRMA_*`; si no, firma de depuración). |
| `flutter/android/app/build.gradle`, `AndroidManifest.xml`, `res/values/strings.xml`, `res/values/ic_launcher_background.xml`, `res/mipmap-*` | Android: identificador `ar.com.datamek.remoto` (convive con RustDesk oficial), nombre DATAMEK Remoto, íconos DATAMEK. |
| `.github/workflows/` | Se quitaron los flujos de RustDesk que se disparan solos (push, PR, horario). |
| `flutter/lib/common.dart` (DATAMEK Remoto **1.5.4**) | El enlace `datamek-remoto://connection/new/<id>?nombre=<texto>` guarda `nombre` como alias del equipo antes de conectar (función `datamekGuardarNombre`: sin saltos de línea, máx. 60 caracteres), así la pestaña muestra el cliente y el equipo. Versión 1.5.4 en `Cargo.toml`, `libs/portable/Cargo.toml`, `Cargo.lock`, `flutter/pubspec.yaml` y los flujos. |

La clave **privada** del servidor nunca está en este repositorio.
