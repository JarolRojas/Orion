#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
HYPR_SOURCE="$REPO_DIR/hypr"
CONFIG_DIR="$HOME/.config"
HYPR_DIR="$CONFIG_DIR/hypr"
SETTINGS_FILE="$CONFIG_DIR/orion/settings.json"
HYPR_VARS_FILE="$CONFIG_DIR/orion/hypr_vars.lua"
STATE_DIR="$HOME/.local/state/orion"
BACKUP_RECORD="$STATE_DIR/hypr-backup-path"
BIN_DIR="$HOME/.local/bin"
ORION_BIN="$BIN_DIR/orion"
DATA_DIR="$HOME/.local/share/orion"
STYLES_DEST="$DATA_DIR/assets/styles"
WALLPAPERS_DEST="$DATA_DIR/assets/wallpapers"
ACTION="install"
NON_INTERACTIVE=0
LANGUAGE="en"
TERMINAL="ghostty"
KB_LAYOUT=""

usage() {
    cat <<'EOF'
Usage: ./install.sh [--update|--uninstall] [--non-interactive]

Install Orion's Hyprland configuration and Arch Linux dependencies.
  --update           Re-run installation without duplicating an existing link.
  --uninstall        Remove Orion's link and restore the recorded backup.
  --non-interactive  Use saved preferences, or en/ghostty on first install.
  -h, --help         Show this help.

Uso: ./install.sh [--update|--uninstall] [--non-interactive]

Instala la configuración de Hyprland de Orion y las dependencias de Arch Linux.
  --update           Repite la instalación sin duplicar un enlace existente.
  --uninstall        Elimina el enlace de Orion y restaura la copia registrada.
  --non-interactive  Usa preferencias guardadas, o en/ghostty al instalar.
  -h, --help         Muestra esta ayuda.
EOF
}

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_ACCENT=$'\033[1;36m'
    C_OK=$'\033[1;32m'
    C_WARN=$'\033[1;33m'
    C_ERR=$'\033[1;31m'
    C_DIM=$'\033[2m'
else
    C_RESET=""
    C_BOLD=""
    C_ACCENT=""
    C_OK=""
    C_WARN=""
    C_ERR=""
    C_DIM=""
fi

print_banner() {
    printf '%s%sOrion Installer%s\n' "$C_BOLD" "$C_ACCENT" "$C_RESET"
}

msg_info() {
    local message="$1"
    if [[ "$LANGUAGE" == "es" ]]; then
        message="$2"
    fi
    printf '%s[orion]%s %s\n' "$C_ACCENT" "$C_RESET" "$message"
}

msg_ok() {
    local message="$1"
    if [[ "$LANGUAGE" == "es" ]]; then
        message="$2"
    fi
    printf '%s[ok]%s %s\n' "$C_OK" "$C_RESET" "$message"
}

msg_warn() {
    local message="$1"
    if [[ "$LANGUAGE" == "es" ]]; then
        message="$2"
    fi
    printf '%s[warn]%s %s\n' "$C_WARN" "$C_RESET" "$message"
}

msg_err() {
    local message="$1"
    if [[ "$LANGUAGE" == "es" ]]; then
        message="$2"
    fi
    printf '%s[error]%s %s\n' "$C_ERR" "$C_RESET" "$message"
}

die() {
    msg_err "$1" "$2" >&2
    exit 1
}

load_preferences() {
    local line
    if [[ -f "$SETTINGS_FILE" ]]; then
        while IFS= read -r line; do
            if [[ "$line" =~ \"language\"[[:space:]]*:[[:space:]]*\"(en|es)\" ]]; then
                LANGUAGE="${BASH_REMATCH[1]}"
            fi
            if [[ "$line" =~ \"terminal\"[[:space:]]*:[[:space:]]*\"(ghostty|kitty|alacritty|foot|none)\" ]]; then
                TERMINAL="${BASH_REMATCH[1]}"
            fi
            if [[ "$line" =~ \"kb_layout\"[[:space:]]*:[[:space:]]*\"([a-zA-Z0-9,_-]+)\" ]]; then
                KB_LAYOUT="${BASH_REMATCH[1]}"
            fi
        done < "$SETTINGS_FILE"
    fi
    if [[ -z "$KB_LAYOUT" && -f "$HYPR_VARS_FILE" ]]; then
        while IFS= read -r line; do
            if [[ "$line" =~ kb_layout[[:space:]]*=[[:space:]]*\"([a-zA-Z0-9,_-]+)\" ]]; then
                KB_LAYOUT="${BASH_REMATCH[1]}"
            fi
        done < "$HYPR_VARS_FILE"
    fi
}

detect_kb_layout() {
    local line
    local keymap=""
    if [[ -n "$KB_LAYOUT" ]]; then
        return
    fi
    if [[ -r /etc/vconsole.conf ]]; then
        while IFS= read -r line; do
            if [[ "$line" =~ ^[[:space:]]*KEYMAP=(.*)$ ]]; then
                keymap="${BASH_REMATCH[1]}"
                keymap="${keymap//[[:space:]\"\']/}"
                break
            fi
        done < /etc/vconsole.conf
    fi
    case "$keymap" in
        es*) KB_LAYOUT="es" ;;
        la-latin1|latam*) KB_LAYOUT="latam" ;;
        us*) KB_LAYOUT="us" ;;
        de*) KB_LAYOUT="de" ;;
        fr*) KB_LAYOUT="fr" ;;
        pt*) KB_LAYOUT="pt" ;;
        it*) KB_LAYOUT="it" ;;
        uk|gb*) KB_LAYOUT="gb" ;;
    esac
    if [[ -z "$KB_LAYOUT" ]]; then
        if [[ "$LANGUAGE" == "es" ]]; then
            KB_LAYOUT="es"
        else
            KB_LAYOUT="us"
        fi
    fi
}

prompt_preferences() {
    local reply
    if [[ "$NON_INTERACTIVE" == 1 ]]; then
        detect_kb_layout
        return
    fi

    while true; do
        printf 'Language / Idioma [en/es] (%s): ' "$LANGUAGE"
        if ! read -r reply; then
            reply=""
        fi
        reply="${reply:-$LANGUAGE}"
        if [[ "$reply" == "en" || "$reply" == "es" ]]; then
            LANGUAGE="$reply"
            break
        fi
        printf 'Please enter en or es. / Escribe en o es.\n'
    done

    while true; do
        if [[ "$LANGUAGE" == "es" ]]; then
            printf 'Terminal [ghostty/kitty/alacritty/foot/none] (%s): ' "$TERMINAL"
        else
            printf 'Terminal [ghostty/kitty/alacritty/foot/none] (%s): ' "$TERMINAL"
        fi
        if ! read -r reply; then
            reply=""
        fi
        reply="${reply:-$TERMINAL}"
        case "$reply" in
            ghostty|kitty|alacritty|foot|none)
                TERMINAL="$reply"
                break
                ;;
            *)
                msg_err "Choose one of the listed terminals." "Elige una de las terminales indicadas."
                ;;
        esac
    done

    detect_kb_layout
    while true; do
        if [[ "$LANGUAGE" == "es" ]]; then
            printf 'Distribución de teclado (ej. es, us, latam) (%s): ' "$KB_LAYOUT"
        else
            printf 'Keyboard layout (e.g. us, es, latam) (%s): ' "$KB_LAYOUT"
        fi
        if ! read -r reply; then
            reply=""
        fi
        reply="${reply:-$KB_LAYOUT}"
        if [[ "$reply" =~ ^[a-zA-Z0-9,_-]+$ ]]; then
            KB_LAYOUT="$reply"
            break
        fi
        msg_err \
            "Use only letters, numbers, commas, underscores, or hyphens." \
            "Usa solo letras, números, comas, guiones bajos o guiones."
    done
}

write_preferences() {
    mkdir -p -- "$CONFIG_DIR/orion" "$STATE_DIR"
    if [[ ! -f "$SETTINGS_FILE" ]]; then
        printf '{\n  "language": "%s",\n  "terminal": "%s",\n  "kb_layout": "%s"\n}\n' \
            "$LANGUAGE" "$TERMINAL" "$KB_LAYOUT" > "$SETTINGS_FILE"
    fi
    printf 'return {\n    language = "%s",\n    terminal = "%s",\n    kb_layout = "%s",\n}\n' \
        "$LANGUAGE" "$TERMINAL" "$KB_LAYOUT" > "$HYPR_VARS_FILE"
}

check_install_environment() {
    [[ "$EUID" -ne 0 ]] || die \
        "Run this installer as a regular user, not root." \
        "Ejecuta este instalador como usuario normal, no como root."
    [[ -f /etc/arch-release ]] || die \
        "This installer supports Arch Linux only." \
        "Este instalador solo admite Arch Linux."
    local command_name
    for command_name in pacman sudo systemctl; do
        command -v "$command_name" >/dev/null 2>&1 || die \
            "Required command not found: $command_name" \
            "No se encontró el comando requerido: $command_name"
    done
}

has_active_display_manager() {
    local service
    for service in \
        display-manager.service sddm.service gdm.service lightdm.service \
        greetd.service ly.service; do
        if systemctl is-enabled --quiet "$service" 2>/dev/null; then
            return 0
        fi
    done
    return 1
}

install_dependencies() {
    local packages=(
        hyprland hyprpaper hyprlock gtk4 gtk4-layer-shell librsvg inter-font adwaita-icon-theme
        pipewire wireplumber networkmanager bluez bluez-utils playerctl
        brightnessctl polkit-gnome xdg-desktop-portal-hyprland wl-clipboard
        pkgconf cmake meson cpio
    )
    local pacman_options=(-S --needed)
    local sudo_command=(sudo)
    local install_sddm=0
    if ! command -v cargo >/dev/null 2>&1; then
        packages+=(rustup)
    fi
    if [[ "$TERMINAL" != "none" ]]; then
        packages+=("$TERMINAL")
    fi
    if has_active_display_manager; then
        msg_info "Preserving the existing enabled display manager." \
            "Se conservará el gestor de pantalla habilitado existente."
    else
        packages+=(sddm)
        install_sddm=1
    fi
    if [[ "$NON_INTERACTIVE" == 1 ]]; then
        pacman_options+=(--noconfirm)
        sudo_command=(sudo -n)
    fi

    msg_info "Installing required packages..." "Instalando los paquetes necesarios..."
    "${sudo_command[@]}" pacman "${pacman_options[@]}" "${packages[@]}"
    "${sudo_command[@]}" systemctl enable NetworkManager
    if [[ -d /sys/class/bluetooth ]]; then
        "${sudo_command[@]}" systemctl enable bluetooth
    fi
    if [[ "$install_sddm" == 1 ]]; then
        "${sudo_command[@]}" systemctl enable sddm.service
        msg_ok "SDDM is enabled for graphical login on the next reboot." \
            "SDDM está habilitado para el inicio de sesión gráfico en el próximo reinicio."
    fi
}

configure_gtk_buttons() {
    local gtk_version settings_file temp_file
    for gtk_version in 3.0 4.0; do
        settings_file="$CONFIG_DIR/gtk-$gtk_version/settings.ini"
        if ! mkdir -p -- "${settings_file%/*}" || ! touch -- "$settings_file"; then
            msg_warn "Could not prepare GTK $gtk_version settings." \
                "No se pudo preparar la configuración de GTK $gtk_version."
            continue
        fi
        if ! temp_file="$(mktemp "$settings_file.tmp.XXXXXX")"; then
            msg_warn "Could not create a temporary GTK settings file." \
                "No se pudo crear un archivo temporal de configuración GTK."
            continue
        fi
        if ! awk '
            function write_layout() {
                if (in_settings && !layout_written) {
                    print "gtk-decoration-layout=close,minimize,maximize:"
                    layout_written = 1
                }
            }
            /^[[:space:]]*\[/ {
                write_layout()
                in_settings = ($0 ~ /^[[:space:]]*\[Settings\][[:space:]]*$/)
                if (in_settings) settings_found = 1
            }
            in_settings && /^[[:space:]]*gtk-decoration-layout[[:space:]]*=/ {
                if (!layout_written) print "gtk-decoration-layout=close,minimize,maximize:"
                layout_written = 1
                next
            }
            { print }
            END {
                write_layout()
                if (!settings_found) {
                    if (NR > 0) print ""
                    print "[Settings]"
                    print "gtk-decoration-layout=close,minimize,maximize:"
                }
            }
        ' "$settings_file" > "$temp_file"; then
            rm -f -- "$temp_file"
            msg_warn "Could not update GTK $gtk_version button layout." \
                "No se pudo actualizar la disposición de botones de GTK $gtk_version."
            continue
        fi
        if ! mv -- "$temp_file" "$settings_file"; then
            rm -f -- "$temp_file"
            msg_warn "Could not save GTK $gtk_version button layout." \
                "No se pudo guardar la disposición de botones de GTK $gtk_version."
        fi
    done
    if command -v gsettings >/dev/null 2>&1; then
        gsettings set org.gnome.desktop.wm.preferences button-layout 'close,minimize,maximize:' 2>/dev/null || true
    fi
}

build_and_install_orion_bars() {
    msg_info "Building the orion-bars plugin..." \
        "Compilando el complemento orion-bars..."
    if ! make -C "$REPO_DIR/plugins/orion-bars"; then
        msg_warn "Could not build orion-bars; continuing without it." \
            "No se pudo compilar orion-bars; la instalación continuará sin él."
        return 0
    fi
    install -Dm755 "$REPO_DIR/plugins/orion-bars/orion-bars.so" \
        "$DATA_DIR/plugins/orion-bars.so"
    hyprpm disable hyprbars 2>/dev/null || true
    msg_ok "orion-bars is installed." "orion-bars está instalado."
}

build_and_install_orion_expose() {
    msg_info "Building the orion-expose plugin..." \
        "Compilando el complemento orion-expose..."
    if ! make -C "$REPO_DIR/plugins/orion-expose"; then
        msg_warn "Could not build orion-expose; continuing without it." \
            "No se pudo compilar orion-expose; la instalación continuará sin él."
        return 0
    fi
    install -Dm755 "$REPO_DIR/plugins/orion-expose/orion-expose.so" \
        "$DATA_DIR/plugins/orion-expose.so"
    msg_ok "orion-expose is installed." "orion-expose está instalado."
}

is_orion_link() {
    [[ -L "$HYPR_DIR" ]] \
        && [[ "$(readlink -f -- "$HYPR_DIR" 2>/dev/null)" == "$HYPR_SOURCE" ]]
}

link_configuration() {
    local backup=""
    if is_orion_link; then
        msg_info "The Orion configuration link is already installed." \
            "El enlace de configuración de Orion ya está instalado."
        return
    fi
    if [[ -L "$HYPR_DIR" ]]; then
        die "Another symlink exists at $HYPR_DIR; refusing to replace it." \
            "Ya existe otro enlace simbólico en $HYPR_DIR; no se reemplazará."
    fi
    if [[ -e "$HYPR_DIR" ]]; then
        backup="$HYPR_DIR.orion-backup-$(date +%Y%m%d-%H%M%S)"
        [[ ! -e "$backup" && ! -L "$backup" ]] || die \
            "Backup path already exists: $backup" \
            "La ruta de copia de seguridad ya existe: $backup"
        mv -- "$HYPR_DIR" "$backup"
        printf '%s\n' "$backup" > "$BACKUP_RECORD"
        msg_ok "Existing configuration backed up to $backup" \
            "La configuración anterior se guardó en $backup"
    fi
    ln -s -- "$HYPR_SOURCE" "$HYPR_DIR"
    msg_ok "Linked $HYPR_SOURCE to $HYPR_DIR" "Enlazado $HYPR_SOURCE con $HYPR_DIR"
}

build_and_install_orion() {
    if [[ ! -f "$REPO_DIR/Cargo.toml" ]]; then
        return
    fi
    if command -v rustup >/dev/null 2>&1 && ! cargo --version >/dev/null 2>&1; then
        rustup default stable
    fi
    msg_info "Building the Orion release binary..." \
        "Compilando el binario de Orion en modo release..."
    (cd "$REPO_DIR" && cargo build --release)
    msg_ok "Orion release binary built successfully." \
        "Binario de Orion compilado correctamente en modo release."
    install -Dm755 "$REPO_DIR/target/release/orion" "$ORION_BIN"
    mkdir -p -- "$STYLES_DEST"
    cp -f -- "$REPO_DIR"/assets/styles/*.css "$STYLES_DEST/"
    if [[ -d "$REPO_DIR/assets/wallpapers" ]]; then
        mkdir -p -- "$WALLPAPERS_DEST"
        cp -f -- "$REPO_DIR"/assets/wallpapers/* "$WALLPAPERS_DEST/"
    fi
    if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
        msg_warn "Add ~/.local/bin to your PATH to run orion." \
            "Añade ~/.local/bin a tu PATH para ejecutar orion."
    fi
}

uninstall() {
    rm -f -- "$ORION_BIN"
    rm -rf -- "$DATA_DIR"
    local backup=""
    local backup_name
    if [[ -L "$HYPR_DIR" ]] && ! is_orion_link; then
        die "The symlink at $HYPR_DIR is not managed by Orion." \
            "El enlace simbólico en $HYPR_DIR no pertenece a Orion."
    fi
    if [[ -e "$HYPR_DIR" ]] && [[ ! -L "$HYPR_DIR" ]]; then
        die "A non-symlink configuration exists; refusing to overwrite it." \
            "Ya existe una configuración que no es un enlace; no se sobrescribirá."
    fi
    if [[ -f "$BACKUP_RECORD" ]]; then
        IFS= read -r backup < "$BACKUP_RECORD" || true
        backup_name="${backup##*/}"
        [[ -n "$backup" && "$backup" == "$CONFIG_DIR/$backup_name" \
            && "$backup_name" == hypr.orion-backup-* ]] || die \
            "The recorded backup path is invalid; restore it manually." \
            "La ruta de copia registrada no es válida; restaúrala manualmente."
        [[ -e "$backup" ]] || die \
            "The recorded backup no longer exists: $backup" \
            "La copia de seguridad registrada ya no existe: $backup"
    fi
    if is_orion_link; then
        rm -- "$HYPR_DIR"
    fi
    if [[ -n "$backup" ]]; then
        mv -- "$backup" "$HYPR_DIR"
        rm -f -- "$BACKUP_RECORD"
        msg_ok "Restored your previous Hyprland configuration." \
            "Se restauró tu configuración anterior de Hyprland."
    fi
    msg_ok "Orion's Hyprland link has been removed." \
        "Se eliminó el enlace de Hyprland de Orion."
}

while [[ "$#" -gt 0 ]]; do
    case "$1" in
        --update) ACTION="update" ;;
        --uninstall) ACTION="uninstall" ;;
        --non-interactive) NON_INTERACTIVE=1 ;;
        -h|--help) usage; exit 0 ;;
        *)
            msg_err "Unknown option: $1" "Opción desconocida: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

load_preferences
print_banner
if [[ "$ACTION" == "uninstall" ]]; then
    uninstall
    exit 0
fi

prompt_preferences
check_install_environment
write_preferences
install_dependencies
link_configuration
configure_gtk_buttons
build_and_install_orion_bars
build_and_install_orion_expose
build_and_install_orion
if [[ "$ACTION" == "update" ]]; then
    msg_info "Orion update completed." "Actualización de Orion completada."
else
    msg_info "Orion installation completed. Start Hyprland to load it." \
        "Instalación de Orion completada. Inicia Hyprland para cargarla."
fi
