# Orion

Entorno de escritorio modular para **Hyprland** construido desde cero en **Rust + GTK4 + `gtk4-layer-shell`**.

## Flujo de desarrollo multi-agente (Ahorro máximo de tokens)

Orion separa la arquitectura de la implementación en 3 niveles:

| Nivel | Herramienta | Rol | Dónde lee sus reglas |
| :--- | :--- | :--- | :--- |
| **1. Cabeza / Arquitecto** | **Antigravity (`agy`)** | Diseña, planifica en `docs/plans/`, delega, audita diffs completos en UI/Hyprland, mantiene `docs/DEVLOG.md` y `docs/ai-trace.md` | `GEMINI.md`, `.agents/rules/`, `.agents/skills/` |
| **2. Manos (Principal)** | **Kimi** (`claude -p`) | Implementa los planes (hasta 3 intentos contra gates), crea commits inmutables y resume lo hecho | `CLAUDE.md`, `.claude/rules/`, `.claudeignore` |
| **3. Maestro (Respaldo)** | **Claude** (`sonnet`) | Entra automático tras 3 fallos de Kimi, o directo con `/claude` para bugs visuales/runtime o complejos | `CLAUDE.md`, `.claude/rules/`, `.claudeignore` |

## Configuración rápida en Arch Linux (una sola vez)

Guarda tu API Key de Moonshot **fuera** del repositorio:

```bash
mkdir -p ~/.config/orion
cat <<'EOF' > ~/.config/orion/kimi.env
export MOONSHOT_API_KEY="sk-tu-clave-de-moonshot"
export KIMI_MODEL="kimi-k3.1-pro[1m]"
export KIMI_EFFORT="medium"
EOF
chmod 600 ~/.config/orion/kimi.env
```

Asegúrate de haber iniciado sesión una vez en Claude (`claude auth login`) para que el nivel Maestro funcione cuando haga falta.

## Cómo trabajar

```bash
cd ~/Projects/orion   # o ~/orion en tu Arch
agy
```

- Pídele en español lo que quieres construir (por ejemplo: *«Empecemos la Fase 1»*). `agy` redactará el plan y lanzará `./tools/run-coder.sh` (hasta **3 intentos** de Kimi → fallback automático a Claude si fallan).
- Si algo compila pero falla visualmente o en ejecución, o quieres que entre Claude directo con todo el historial de intentos: escribe **`/claude <explicación de lo que pasa>`**.
- Toda la trazabilidad y commits quedan guardados de forma permanente en `docs/DEVLOG.md` y `docs/ai-trace.md`.
