# Dawn of War IV — Base de Connaissances Coaching (v2.1 — Post-Patch 2)

> **Statut :** Source de vérité unique (*Single Source of Truth*) consolidée au **17 décembre 2026**
> **Build officiel live :** **Patch 2** (`17 déc. 2026`, SteamDB Build `27447005`) — Walkers buff + rééquilibrage Orks (nerf Beast Snagga Boyz, buff Squighog Riders, Stormboyz, Mega Nobz, Deff Dread, Gorkanaut).
> **Couverture :** 45+ vidéos pro/high-Elo (Marinelord, Inekura, Salty Scarab, Bikerushownz, Turin, uThermal, N7 SHARK, RektbyProtoss, nogioski, Anthonyontv, WreakingHavoc, Noob Nath, ZenOvermind, WintergamingTV, Zerkovich, ItalianSpartacus, Solo-Brit, Costin Gaming, ThatAverageIdiot, Beastyqt, RTS_Papercut) + Patch Notes officiels + Datamines (`dawnofcalc.com`, `dow4codex.com`, `dow4tactics.wiki`, `metabot.gg`, `th.gl`).

---

## 1. Architecture de la Base (8 Modules Canoniques)

Chaque sujet n'existe désormais qu'à **un seul endroit** pour éliminer tout doublon et toute contradiction :

| Module | Contenu & Usage |
| :--- | :--- |
| **[00_INDEX_AND_PATCHES.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/00_INDEX_AND_PATCHES.md)** | Ce fichier : index, historique complet des patchs (1.0.3 → Patch 1) et hiérarchie meta live. |
| **[01_CORE_MECHANICS_MATH.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/01_CORE_MECHANICS_MATH.md)** | Formules vérifiées : Armure/AP (-8 %), tir en mouvement/mêlée (-30 %), Couvert, Vétérance, Upkeep & Decay, Refund 50 %, Pooling 2v2/3v3, Micro & UI. |
| **[02_COACHING_REPLAY_RUBRIC.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/02_COACHING_REPLAY_RUBRIC.md)** | Grille d'analyse de replay en 14 points (1v1 Annihilation, 1v1 VP, 2v2) + Red Flags rapides par faction. |
| **[03_NECRONS_PLAYBOOK.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/03_NECRONS_PLAYBOOK.md)** | **Playbook Principal Nécrons** : économie Matrice/2v2, 2 Commandants, Arbre Tech exact (T1–T4), 15 unités + DPS/AP, builds Marinelord & Salty Scarab, transition AT T3/T4, et les 4 Matchups. |
| **[04_SPACE_MARINES_META.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/04_SPACE_MARINES_META.md)** | Meta SM post-Patch 1 (Outriders + Bike Chaplain post +50 % PV QG, Bladeguard S-Tier, Gladiator Reaper, 0 CP Precognition, Cluster Bombs 3s) + comment les battre. |
| **[05_ORKS_META.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/05_ORKS_META.md)** | Meta Orks post-Patch 1 (S-Tier ladder : Beast Snagga Thump Gun Ranged, Squighogs, Warboss Shokk Rifle, Gunwagons, Rok Drop 3s) + comment les battre. |
| **[06_ADMECH_META.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/06_ADMECH_META.md)** | Meta AdMech post-Patch 1 (post-nerf Ruststalkers → Kataphron Breachers, Electro-Priests -6 Armure, Ironstriders Lv5, Skorpius Lv7, Voidshield Endgame) + comment les battre. |
| **[07_SOURCES_AND_AUDIT.md](file:///C:/Users/loupa/.gemini/antigravity/scratch/dow4-coach/knowledge/07_SOURCES_AND_AUDIT.md)** | Journal complet des erreurs/contradictions corrigées (v1 → v2), items à vérifier en jeu, et catalogue propre des vidéos/outils. |

---

## 2. Historique Complet des Patchs (1er – 17 Décembre 2026)

| Date | Version Officielle | Build SteamDB | Impact Compétitif MP |
| :--- | :--- | :--- | :--- |
| 17 déc. 2026 | **Patch 2** | `27447005` | **Buff Walkers** (survivabilité + dégâts contre groupes). **Orks** : fix/nerf *Beast Snagga Boyz* (Thump Guns vs véhicules/bâtiments, -PV/-Armure, +XP vétérance) ; buff *Squighog Riders* (+PV/+mêlée hors bât.), *Stormboyz* (-Req, +PV/+mêlée), *Mega Nobz* (+PV, Invulnerable Save), *Deff Dread* (-Req, +PV/+mêlée/+Big Shoota/+Kustom Mega-Blasta), *Gorkanaut* (+PV). |
| 1 déc. 2026 | **Hotfix 1.0.3** *(Early Play)* | `27061036` | Stabilité, Steam Cloud, lobbies. Aucun changement d'équilibrage. |
| 3 déc. 2026 | **Day 1 / Launch Patch** | `27088309` | Fix bug Terminators/Meganobz immortels à 0 PV, ultrawide 32:9, crashes. |
| 4 déc. 2026 | **Hotfix 1.0.5** | `27144697` | **Équilibrage & anti-exploits** (Commanders, AdMech, Chronomancer, SM Reserve). |
| 8 déc. 2026 | **Hotfix 1.0.6** | `27209568` | Fix crash Nécrons, fix exploit spawn illégitime, fix erreurs CPU. **0 balance.** |
| **10 déc. 2026** | **Patch 1** *(Live)* | **`27288060`** | **Refonte majeure** : input lag réduit, QG +50 % PV, nerf Ruststalkers, nerf Translocation & Gravity Pulse, alertes Stratagèmes raccourcies. |
| 11–15 déc. 2026 | *(Aucun patch)* | `27288060` | Confirmé aucun hotfix/Patch 2 déployé. |

---

## 3. Détail Exact des Changements Compétitifs Actifs

### Hotfix 1.0.5 (4 déc. 2026)
- **Exploits Commanders corrigés (toutes factions)** : fin du partage d'arme mêlée Commander/escouade ; fin du bug de gonflement permanent des PV en swappant d'arme.
- **AdMech — Technoarcheologist** : `Litany of the Electromancer` massivement réduit vs Véhicules (**`×10` → `×2`**) et Bâtiments.
- **AdMech — Skitarii Marshal** : fin du « Marshal immortel » (fix double-proc `Directed Binharic Entanglement` + nerf DR ; nerf DR `Cantic Thrallnet` ; fix invincibilité `Battlefield Processing Cortex`).
- **Nécrons — Chronomancien** : réduction des bonus d'invulnerable save sur `Timesplitter Mantle` et `Autodivinator`.
- **Space Marines** : réduction des coûts Reserve pour `Redemptor Dreadnought`, `Terminator Squad` et `Eradicator Squad`.

### Patch 1 (10 déc. 2026 — Build `27288060`)
1. **Réactivité & Technique** :
   - Réduction majeure de l'**input delay** (sélection et ordres) dans tous les modes → augmente le plafond mécanique (kiting SM, micro AdMech, cavalerie Ork, micro Spectres/Traqueurs).
   - Fix crash de la **Réserve Nécron** en usage intensif ; fix verrouillage curseur plein écran ; fix hotkeys Build Menu.
   - Matchmaking accéléré (tolérance MMR élargie sur 3 min, timer de file, chat post-match, retour direct onglet Ranked).
2. **PV de tous les Quartiers Généraux (+50 %)** *(tue les cheeses HQ-snipe T1/T2)* :
   - SM `Chapter Keep` : `10 000` → **`15 000 PV`**
   - AdMech `Dominus Forgeshrine` : `8 000` → **`12 000 PV`**
   - Orks `Mega Bossbunka` : `8 000` → **`12 000 PV`**
   - Nécrons `Tomb Citadel I / II / III / IV` : `8k / 10.5k / 13k / 16k` → **`12 000 / 15 750 / 19 500 / 24 000 PV`**
3. **AdMech — `Sicarian Ruststalkers` lourdement nerfés** :
   - Dégâts `Transonic Blades` : `1 400` → **`1 200`** (**-14,3 %**)
   - Armor Penetration : **`6` → `4`** (**-2 AP**)
   - Multiplicateur vs Véhicules : **`×1.0` → `×0.3`** (**-70 %**)
   - Multiplicateur vs Structures : **`×0.7` → `×0.2`** (**-71,4 %**)
   - Coût : `240 Req / 18 Pow` → **`300 Req / 35 Pow`** (Stage 1) et **`280 Req / 30 Pow`** (Stage 2).
4. **Stratagèmes & Nécrons** :
   - **`Translocation Science`** *(Nécrons — Seigneur Skorpekh)* : destination désormais **strictement limitée à l'intérieur d'une Matrice énergétique alliée** (fin des drops QG globaux hors Matrice).
   - **`Gravity Pulse`** *(Nécrons)* : cooldown augmenté **`200 s` → `360 s`** (+80 %).
   - **`Precognition`** *(Space Marines — Chief Librarian)* : coût réduit **`4 CP` → `0 CP`** (scan gratuit !).
   - **Délais d'avertissement au sol réduits** *(très dangereux pour les armées lentes Nécrons)* :
     - Orks `Rok Drop` : `4.5 s` → **`3.0 s`**
     - Orks `Bomb Squig Stampede` : `4.5 s` → **`3.0 s`**
     - SM `Thunderhawk Cluster Bombs` : `6.0 s` → **`3.0 s`**
     - SM `Orbital Bombardment` : `6.0 s` → **`4.5 s`**
5. **The Last Stand (pour mémoire, ne pas confondre avec le 1v1 MP)** : buffs de wargear héros (`Warboss`, `Captain`, `Chronomancer`, `Technoarcheologist`) et fix bug dégâts distance après revive du Technoarcheologist.

---

## 4. Hiérarchie Meta Post-Patch 1 (15 Déc. 2026)

- **Ladder général 1v1 (tous Elo)** : **Orks (S-Tier)** explosent grâce aux `Beast Snaggas` intouchés, aux `Rok Drops` à 3s et au nerf de leurs contres ; **Nécrons & Space Marines (A-Tier)** ; **AdMech (A/B-Tier)** plus exigeant en APM mais monstrueux en late.
- **Très haut Elo 1v1 (`dow4codex.com` / Top Ladder)** : **Nécrons & AdMech (Co-Tier A)** dominent par leur scaling de territoire/attrition (VP & Annihilation), **SM & Orks (Tier B/A selon map)** dépendent du tempo early/mid avant que la Matrice ou la Noosphère ne verrouille la carte.
- **Modes de jeu** : **Victory Points (Domination)** récompense le contrôle de zone rapide et les builds tempo/Matrice ; **Annihilation** avantage fortement le scaling T3/T4 (Nécrons `Lokhust/Doomstalker`, AdMech `Skorpius/Voidshield`).
