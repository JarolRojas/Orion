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
ACTION="install"
NON_INTERACTIVE=0
LANGUAGE="en"
TERMINAL="ghostty"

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

msg() {
    if [[ "$LANGUAGE" == "es" ]]; then
        printf '%s\n' "$2"
    else
        printf '%s\n' "$1"
    fi
}

die() {
    msg "$1" "$2" >&2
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
        done < "$SETTINGS_FILE"
    fi
}

prompt_preferences() {
    local reply
    if [[ "$NON_INTERACTIVE" == 1 ]]; then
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
                msg "Choose one of the listed terminals." "Elige una de las terminales indicadas."
                ;;
        esac
    done
}

write_preferences() {
    mkdir -p -- "$CONFIG_DIR/orion" "$STATE_DIR"
    if [[ ! -f "$SETTINGS_FILE" ]]; then
        printf '{\n  "language": "%s",\n  "terminal": "%s"\n}\n' \
            "$LANGUAGE" "$TERMINAL" > "$SETTINGS_FILE"
    fi
    printf 'return {\n    terminal = "%s",\n}\n' "$TERMINAL" > "$HYPR_VARS_FILE"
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

install_dependencies() {
    local packages=(
        hyprland gtk4 gtk4-layer-shell inter-font adwaita-icon-theme
        pipewire wireplumber networkmanager bluez bluez-utils playerctl
        brightnessctl polkit-gnome xdg-desktop-portal-hyprland wl-clipboard
    )
    local pacman_options=(-S --needed)
    local sudo_command=(sudo)
    if [[ "$TERMINAL" != "none" ]]; then
        packages+=("$TERMINAL")
    fi
    if [[ "$NON_INTERACTIVE" == 1 ]]; then
        pacman_options+=(--noconfirm)
        sudo_command=(sudo -n)
    fi

    msg "Installing required packages..." "Instalando los paquetes necesarios..."
    "${sudo_command[@]}" pacman "${pacman_options[@]}" "${packages[@]}"
    "${sudo_command[@]}" systemctl enable NetworkManager
    if [[ -d /sys/class/bluetooth ]]; then
        "${sudo_command[@]}" systemctl enable bluetooth
    fi
}

is_orion_link() {
    [[ -L "$HYPR_DIR" ]] \
        && [[ "$(readlink -f -- "$HYPR_DIR" 2>/dev/null)" == "$HYPR_SOURCE" ]]
}

link_configuration() {
    local backup=""
    if is_orion_link; then
        msg "The Orion configuration link is already installed." \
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
        msg "Existing configuration backed up to $backup" \
            "La configuración anterior se guardó en $backup"
    fi
    ln -s -- "$HYPR_SOURCE" "$HYPR_DIR"
    msg "Linked $HYPR_SOURCE to $HYPR_DIR" "Enlazado $HYPR_SOURCE con $HYPR_DIR"
}

uninstall() {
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
        msg "Restored your previous Hyprland configuration." \
            "Se restauró tu configuración anterior de Hyprland."
    fi
    msg "Orion's Hyprland link has been removed." \
        "Se eliminó el enlace de Hyprland de Orion."
}

while [[ "$#" -gt 0 ]]; do
    case "$1" in
        --update) ACTION="update" ;;
        --uninstall) ACTION="uninstall" ;;
        --non-interactive) NON_INTERACTIVE=1 ;;
        -h|--help) usage; exit 0 ;;
        *)
            msg "Unknown option: $1" "Opción desconocida: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

load_preferences
if [[ "$ACTION" == "uninstall" ]]; then
    uninstall
    exit 0
fi

prompt_preferences
check_install_environment
write_preferences
install_dependencies
link_configuration
if [[ "$ACTION" == "update" ]]; then
    msg "Orion update completed." "Actualización de Orion completada."
else
    msg "Orion installation completed. Start Hyprland to load it." \
        "Instalación de Orion completada. Inicia Hyprland para cargarla."
fi
