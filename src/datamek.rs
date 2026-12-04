//! DATAMEK Remoto — configuración fija de marca y servidor.
//!
//! Este es el ÚNICO lugar con los datos de DATAMEK dentro del motor. Se aplica
//! al arrancar (desde `load_custom_client` / `read_custom_client`) y no se
//! modifica nada más del código de RustDesk, para que actualizar a versiones
//! nuevas sea simple.
//!
//! El servidor y la clave pública se fijan AL COMPILAR con variables de entorno
//! (en GitHub Actions salen de las "variables" del repositorio):
//!   DATAMEK_SERVIDOR = nombre o IP del servidor hbbs (ej. remoto.datamek.com.ar)
//!   DATAMEK_CLAVE    = clave PÚBLICA del servidor (id_ed25519.pub). No es secreta.
//! La clave PRIVADA nunca está acá ni en el repositorio.
//!
//! Basado en RustDesk (AGPL-3.0). Código fuente: github.com/damiandarismendi/datamek-remoto

use hbb_common::config;
use std::sync::Once;

/// Nombre interno: sin espacios, porque Windows lo usa para el servicio
/// (`sc create`), el ejecutable y el enlace `datamek-remoto://`.
pub const NOMBRE_APP: &str = "DATAMEK-Remoto";

pub const SERVIDOR: Option<&str> = option_env!("DATAMEK_SERVIDOR");
pub const CLAVE_PUBLICA: Option<&str> = option_env!("DATAMEK_CLAVE");
/// "1" = versión **DATAMEK Ayuda** para clientes sin abono: solo asistencia
/// atendida, sin botón "Instalar" (no queda nada instalado en la PC).
pub const SOLO_AYUDA: Option<&str> = option_env!("DATAMEK_SOLO_AYUDA");

static APLICADO: Once = Once::new();

fn no_vacio(v: Option<&'static str>) -> Option<&'static str> {
    v.map(str::trim).filter(|s| !s.is_empty())
}

/// Aplica nombre, servidor, clave y ajustes ocultos. Se puede llamar varias
/// veces: solo actúa la primera.
pub fn aplicar() {
    APLICADO.call_once(|| {
        *config::APP_NAME.write().unwrap() = NOMBRE_APP.to_owned();

        let servidor = no_vacio(SERVIDOR);
        let clave = no_vacio(CLAVE_PUBLICA);
        if let (Some(servidor), Some(clave)) = (servidor, clave) {
            *config::PROD_RENDEZVOUS_SERVER.write().unwrap() = servidor.to_owned();
            // Las opciones "forzadas" tienen prioridad sobre lo que el usuario
            // configure: así el motor siempre usa NUESTRO servidor y NUESTRA clave.
            let mut forzadas = config::OVERWRITE_SETTINGS.write().unwrap();
            forzadas.insert("custom-rendezvous-server".to_owned(), servidor.to_owned());
            forzadas.insert("key".to_owned(), clave.to_owned());
            // Las actualizaciones automáticas de RustDesk se desactivan solas
            // al tener otro nombre (`is_custom_client`): las controla DATAMEK.
        } else {
            hbb_common::log::error!(
                "DATAMEK Remoto compilado SIN servidor/clave (DATAMEK_SERVIDOR / DATAMEK_CLAVE)"
            );
        }

        // Ocultar lo que el cliente final no debe tocar.
        let mut incorporadas = config::BUILTIN_SETTINGS.write().unwrap();
        for k in [
            "hide-server-settings",
            "hide-proxy-settings",
            "hide-websocket-settings",
        ] {
            incorporadas.insert(k.to_owned(), "Y".to_owned());
        }
        // Sin API de la versión paga (puerto 21114): no registrar el equipo
        // ni enviar datos ahí. El inventario lo hace el Agente DATAMEK.
        incorporadas.insert("register-device".to_owned(), "N".to_owned());
        // Un solo ícono en las PCs de clientes: el de la app DATAMEK Soporte.
        // El motor no muestra el suyo junto al reloj (las conexiones entrantes
        // igual abren su ventana, así el usuario siempre ve que hay alguien conectado).
        incorporadas.insert("hide-tray".to_owned(), "Y".to_owned());
        drop(incorporadas);

        // Sin cuentas ni libreta de direcciones en la nube (son de la versión
        // paga): los equipos y permisos se manejan en Gestión IT.
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("disable-account".to_owned(), "Y".to_owned());
        if no_vacio(SOLO_AYUDA) == Some("1") {
            config::HARD_SETTINGS
                .write()
                .unwrap()
                .insert("disable-installation".to_owned(), "Y".to_owned());
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn nombre_sin_espacios() {
        assert!(!super::NOMBRE_APP.contains(' '));
    }
}
