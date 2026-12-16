# DoW4 Replay Studio v2.0 (Windows + Linux/Proton + macOS • Tout Agent IA)

**Historique style League of Legends, télémétrie JSON officielle `Player.log`, détection auto des combats, planches HUD natives, base de connaissances Patch 1 (4 factions) et lecteur vidéo annoté pour *Warhammer 40,000: Dawn of War IV*.**

Zéro mod, zéro BepInEx, zéro injection DLL — 100 % safe Ranked.

---

## Installation 1-Clic (Fenêtre Bureau Dédiée — Sans agent requis)

### Windows
1. Dézippe le dossier où tu veux (ex. `C:\DoW4-Replay-Studio`).
2. Double-clique sur **`INSTALL_WINDOWS.bat`** (installe Node.js + FFmpeg si besoin, les dépendances, et crée le raccourci **DoW4 Replay Studio** sur ton Bureau).
3. Double-clique sur **`DoW4 Replay Studio`** (ou `LANCER_STUDIO.vbs`) : le Studio s'ouvre dans **sa propre fenêtre dédiée**.

### Linux / SteamOS (Proton) / macOS
1. Dézippe le dossier puis lance :
   ```bash
   chmod +x install_linux_mac.sh launch_linux_mac.sh
   ./install_linux_mac.sh
   ```
2. Lance **`./launch_linux_mac.sh`** (ou le raccourci `.desktop` créé automatiquement) : le Studio détecte automatiquement ton `Player.log` dans les préfixes Steam Proton (`compatdata/*/pfx/...`) et s'ouvre dans **sa propre fenêtre dédiée**.

---

## 3 Façons de le Connecter à ton IA

### 1. Gemini Web / ChatGPT / Claude.ai (Zéro config, 1-Clic !)
Dans la fenêtre du Studio :
1. Clique sur un match puis sur **`🌐 Pack Gemini / ChatGPT`**.
2. En 1 clic : le Studio extrait les planches HUD + les 3 clips MP4 des gros combats, **copie le prompt complet** (télémétrie + Build Order + méta Patch 1) dans ton presse-papiers et **ouvre le dossier** prêt à glisser-déposer (`Ctrl+V` puis `Ctrl+A` → glisser dans Gemini Web / ChatGPT).
3. Colle la réponse de l'IA dans **`📥 Importer IA`** : les chapitres, flèches sur la vidéo et schéma tactique apparaissent en direct !

### 2. Antigravity (Panneau latéral natif MCP App)
Copie ce dossier dans `%USERPROFILE%\.gemini\config\plugins\dow4-replay-studio\` (ou `~/.gemini/config/plugins/dow4-replay-studio/` sur Linux/macOS).

### 3. Claude Desktop / Cursor / Windsurf / Goose / Gemini CLI (MCP Standard)
Ajoute cette entrée dans la config MCP de ton agent :
```json
{
  "mcpServers": {
    "dow4-replay-studio": {
      "command": "node",
      "args": ["C:\\chemin\\vers\\dow4-replay-studio\\server\\index.mjs"]
    }
  }
}
```
Ton agent pilote directement la fenêtre du Studio (`http://127.0.0.1:17420`) en temps réel via `present_coaching`.

---

## Optionnel (Windows) : Auto-Record PvP + Archivage `Player.log`
Lance `recorder\install-autorecord.ps1` une fois pour enregistrer automatiquement uniquement les matchs PvP (campagne/IA ignorées) et archiver chaque `Player.log` avant que le jeu ne l'écrase.
