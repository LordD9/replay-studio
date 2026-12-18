# 03 — Playbook Officiel Nécrons (Single Source of Truth — Post-Patch 2)

> *Consolidé post-Patch 2 (`v1.0.8`, `Build 27447005`, 18 déc. 2026) : MarineLorD (Top-3 / Ladder Rush Day 2 Top-30 World), The Salty Scarab, uThermal, Bikerushownz, `dawnofcalc.com`, `dow4codex.com`, `th.gl`, et vérifications terrain directes dans les replays de Saussette.*

---

## 1. Mécaniques Uniques Nécrons (Faits Vérifiés Post-Patch 2)
- **Correctifs & méta Patch 2 (`v1.0.8`, Build `27447005`)** : bug du revenu `Dominion` inférieur à la normale corrigé sur certaines cartes 4 joueurs (*Ruin's Promise* et *Silent Desolation*) ; priorité accrue à l'anti-véhicules (`Destroyers Lourds Lokhust`) face aux Walkers buffés (`Redemptor Dreadnought`, `Deff Dread`).

- **Monnaie unique (`Dominion`)** : départ `20–30 Dom`, HQ `~24.6 Dom/min`. Le revenu vient surtout du **% de surface de carte** couvert par la **Matrice énergétique** (*Power Matrix*), plafonné vers **`+100 Dom/min`**.
- **Power Matrix (Matrice énergétique)** :
  - **Buffs garantis en jeu** : **`-20 %` temps de renfort gratuit** (*auto-replenish*, ex. ~20s/modèle sur Spectres/Scarabées) + **regen PV hors combat**.
  - **⚠️ Bug connu (`+20 % dégâts`)** : codé dans les fichiers mais rapporté à **`0 %` en jeu** (ne pas compter dessus hors wargear du Chronomancien comme `Cynosure of Eradication`).
  - **Tech carte (Inakura / Salty Scarab)** : la Matrice **traverse le terrain infranchissable** (rochers/murs) → cache tes Convergences derrière les obstacles !
  - **Tech obligatoire T2** : **`Expansion implacable` (`Relentless Expansion`)** (gratuite dès Citadelle II) = **`+50 %` rayon de Matrice** sur toutes tes structures (**+125 % de surface** par pylône !).
  - **Échelle 1v1 vs 2v2/3v3** : une Convergence (`7 Dom`) bien espacée rapporte **`~3–4 Dom/min` en 1v1**, mais seulement **`~1–2 Dom/min` en 2v2/3v3** (scaling par taille de map). Toujours vérifier le chiffre vert sous le curseur avant de poser (éviter les `+0` collés à la Citadelle).
- **Power Nodes (`Power Crucible`, `10 Dom`)** : réduisent le **coût** de toute l'armée/bâtiments (**`~-10 %` multiplicatif** par Crucible testé en jeu : ex. Skorpekh Lord `56 → 45 [2] → 37 [4]`, plafond max rapporté **`-50 %`** sur 3 Power Nodes maxés). **Attention** : aucune protection anti-capture — perdre le nœud offre le Crucible à l'ennemi !
- **Requisition Points (`Protocol Relay`, `10 Dom`)** : `+4 Dom/min` nu + accélère la vitesse de prod locale. Upgrades = `+2 Dom/min` (**break-even 7m30 → NE JAMAIS upgrader pour l'éco** ; uniquement `Protocol Relay II` pour sa tourelle Tesla défensive / bloquer les cap rapides d'Outriders).
- **Galerie de Résurrection (`25 Dom`, 2 500 PV)** :
  - Tunée sur **1 seul type d'unité** à la fois. Ressuscite gratuitement (~20–60s) **sans vétérance ni wargear** (sauf recherche `Undying Legions` → Vet 1).
  - **Pas de file d'attente** : si une 2e escouade du même type meurt pendant la résurrection, elle est perdue définitivement.
  - **Exclusions confirmées** : **Monolithe**, **Écharde C'tan**, Commandants — et Marinelord signale le **Rôdeur du Triarcat** comme non-ressuscitable (10 emplacements en Galerie sur 11 unités non-épiques).
- **FAILLE LÉTALE QG (uThermal)** : même avec **+50 % PV en Patch 1** (`12k / 15.75k / 19.5k / 24k`), les Nécrons **NE PEUVENT PAS reconstruire leur QG (limite = 1)**. En base-race, défends immédiatement !
- **Les 4 Stratagèmes MP Officiels Nécrons (Post-Patch 1)** :
  1. **`Gravity Pulse`** *(Tous Commandants, 9 CP)* : gros AoE + DoT (**friendly fire actif !**). **Cooldown nerfé `200s → 360s` en Patch 1** → réserver aux blobs Max Waaagh!, bunkers ou Voidshields. *(Souvent surnommé « Singularity / Trou Noir » par la commu.)*
  2. **`Translocation Science`** *(Seigneur Skorpekh, 5 CP, 4m CD)* : téléporte jusqu'à 5 escouades. **Nerf Patch 1 : destination STRICTEMENT à l'intérieur d'une Matrice alliée** (fin des drops QG hors Matrice).
  3. **`Solar Pulse`** *(Seigneur Skorpekh, 3 CP)* : réduit dégâts ennemis & supprime le couvert.
  4. **`Remastered Efficiency`** *(Chronomancien, 6 CP)* : accélère construction & Galerie de Résurrection.

---

## 2. Les 2 Commandants Nécrons (Post-Patch 1)

> *Vérifié (`th.gl`, `dawnofcalc.com`, `dow4codex.com`) : les Nécrons n'ont que **2 Commandants MP** — il n'existe pas d'Overlord/Tétrarque séparé en multijoueur.*

| Critère | **Chronomancien (Thothmek)** — *#1 par défaut (Tier A)* | **Seigneur Skorpekh (Lord Ahmnok)** — *Counter-pick* |
| :--- | :--- | :--- |
| **Coût / Stats** | **`45 Dom`** • 2 000 PV • Armure 6 • **40 % Invuln Save** | **`60 Dom`** • 2 200 PV • **Armure 7** • `-30 %` dégâts mêlée |
| **Force clé** | `Aeonstave` (Portée 40, AP 5) + `Channel Aeonstave` (`1 120` dmg, AP 7) **IGNORENT les Invuln Saves** ! `Timesplitter Mantle` (+invuln escouade). | `Murderous Reanimation` (8 % PV/5s en combat), sprint final en mêlée, **NE PEUT PAS RETREAT**. |
| **Wargear prioritaire** | 1. **`Auto-divinateur`** (15 Dom : CP + invuln)<br>2. **`Gaze Tesla / Lightning Burst`** (15 Dom, en **auto-cast**)<br>3. **`Point de mire éradicatrice` (`Cynosure`)** (15 Dom : +dmg Matrice)<br>4. **`Chronométron`** (20 Dom : bloque tir + slow ennemi) / **`Sanctuaire Dimensionnel`** (15 Dom : TP court pour esquiver Rok/Cluster 3s) / **`Transujecteur Photonique`** (10 Dom : cheat-death). | `Twin Hyperphase Harvesters` (8 Dom : cleave), `Eternal Madness` (14 Dom : +100 % dmg), **`Ingrained Superiority`** (22 Dom : **`-2 Armure` ennemie** = +16 % dégâts reçus !), `Interdimensional Oubliette` (invoque Skorpekhs). |
| **Quand le prendre ?** | **90 % des games (1v1 & 2v2)**. Moins cher (-15 Dom), survit, bloque les Gunlines/Outriders, esquive les call-ins 3s. **Toujours attaché** (Guerriers ou Traqueurs) — ré-attacher dès que son escouade saute ! | Contre-pick agressif vs compos très blindées (`-2 Armure`), all-ins Crypte Skorpekh, ou 2v2 si ton allié a besoin d'un tank mêlée. |

---

## 3. Arbre Technologique & Arsenal des 15 Unités (Vérifié Patch 1)

### Paliers Citadelle (sans timer HUD → utilise les déclencheurs visuels !)
- **Citadelle I** (`12 000 PV`, départ) : `Guerriers`, `Scarabées`, `Chronomancien`, `Seigneur Skorpekh`, `Fonderie Canoptek` (`Arachnyde`), `Galerie de Résurrection`, `Convergences`, `Pylônes Sentinelles`.
- **Citadelle II** (`15 Dom` / 20s • `15 750 PV`) :
  - *Déclencheur 1v1* : dès **~5 Convergences** posées (~2:30–3:30) *(retarder de 45s vs Orks pour +1–2 Guerriers)*.
  - *Déclencheur 2v2* : **plus tôt (~2:30)** dès **2–3 Convergences + 2 Scarabées** pour débloquer **`Expansion implacable` (+50 % rayon)** avant de spammer 8–12 Convergences !
  - *Débloque* : `Immortels`, `Traqueurs`, `Rôdeur du Triarcat`, `Spectres Canopteks` (Fonderie), `Crypte des Destroyers` (`Destroyers Skorpekh`), `Protocol Relay II`, **`Expansion implacable`**.
- **Citadelle III** (`55 Dom` / 20s • `19 500 PV`) :
  - *Déclencheur visuel (zéro chrono)* : **dès que ton `Chronomancien` sort** (ou dès `+60/+70 Dom/min` avec `3x Traqueurs + 2x Spectres` en place) → **prochain clic = Citadelle III**, puis pose `Crypte des Destroyers` si blindés en face !
  - *Débloque* : **`Destroyer Lourd Lokhust`** (Crypte), `Factionnaires`, `Pylône Gauss`, `Protocol Relay III`.
- **Citadelle IV** (`80 Dom` / 20s • `24 000 PV` • **double file de prod au QG**) :
  - *Déclencheur* : **uniquement** si la game est bloquée en stalemate (`+80/+100 Dom/min`, armée déjà pleine). Ne JAMAIS arrêter de produire des unités pour économiser 340 Dom vers T4 quand tu es devant !
  - *Débloque* : **`Maraudeur Canoptek`** (*Doomstalker*, Fonderie), **`Monolithe`**, **`Écharde C'tan`**.

### Tableau Complet des 15 Unités Nécrons (Stats `dawnofcalc.com` & jeu FR)

| Unité (FR) | Tier / Bâtiment | Coût / Upk | PV / Armure | Rôle, DPS/AP & Verdict Post-Patch 1 |
| :--- | :--- | :---: | :---: | :--- |
| **Scarabées Canoptek** ⭐ | T1 (Citadelle) | `6` / `1` | 1 050 / Arm 1 | **CORE.** Cap, backcap, scout 1:45, bloquer Gretchin/Datasmith. **1 Scarab perd 1v1 ; 2 Scarabs battent 1 escouade T1.** Cap à 3–4 (4 vs Orks). |
| **Guerriers Nécrons** | T1 (Citadelle) | `12` / `1` | 1 500–2 730 / Arm 2–4 | **Ancre centrale early + escorte Chrono.** Max 1–2 escouades en build Marinelord (2–3 vs Orks / variante Salty Scarab). Ne plus spammer après T2. |
| **Immortels** | T2 (Citadelle) | `20` / `2` | ~1 800 / Arm 4 | **AP 6, Portée 60, Anti-Air** (`Deffkoptas` !). Excellent pivot anti-`Kataphron Breachers` et anti-armure légère/moyenne. |
| **Arachnyde Canoptek** | T1 (Fonderie) | `25` / `3` | Utilitaire | Pose **`Pylône Tombeau`** (2e point de Matrice + warp Réserve — génial chez ton allié en 2v2 dès 8 min !), répare véhicules/Pylônes, pond Scarabées. |
| **Traqueurs (Deathmarks)** ⭐ | T2 (Citadelle) | `30` / `3` | 1 000 / Arm 3 | **S-TIER CORE (max 3x).** **Portée 90**, **97 DPS brut**, **AP 5**, TP `Scatter Leap`. Snipe infanterie, héros, Electro-Priests. **Lancer leurs 2 upgrades dès T2.** TP défensif avant la Galerie ; les séparer contre Rok/Cluster 3s ! |
| **Destroyers Skorpekh** | T2 (Crypte) | `40` / `4` | Mêlée lourde | **Évités en core par Marinelord** : fragiles sous focus, mieux vaut `Spectres`. Utiles seulement en all-in `Seigneur Skorpekh`. |
| **Chronomancien** ⭐ | T1 (Citadelle) | `45` / `4` | 2 000 / Arm 6 (40% inv) | **CORE #1.** Contrôle, survie, `Chronometron`, `Aeonstave` anti-invuln. Toujours attaché. |
| **Rôdeur du Triarcat** | T2 (Citadelle) | `45` / `7` | 3 000 / Arm 6 | **Pont AT T2 mobile.** `Heat Ray` **117,6 DPS, AP 8**, Portée 55 (tire en mouvement) + mode Flamer AoE (hordes Orks). Fragile en T3 (Arm 6), upkeep lourd (7), **non-ressuscitable en Galerie**. |
| **Spectres Canopteks** ⭐ | T2 (Fonderie) | `55` / `6` | 2 400 / **Arm 6** | **S-TIER CORE FRONTLINE.** Traversent les murs, bloquent Outriders/Beast Snaggas, détruisent Convergences/Relays Noosphère. **1re Galerie tunée dessus !** Activer **`Hyperphase Translocation` à ~30 % PV** (invisible + regen 100 % gratuit, 0 XP). |
| **Seigneur Skorpekh** | T1 (Citadelle) | `60` / `5` | 2 200 / **Arm 7** | Counter-pick agressif (`-2 Armure`). **Ne peut pas Retreat** → facile à punir si mal placé. |
| **Factionnaires (Lychguard)** | T3 (Citadelle) | `50` / `6` | Mêlée élite | **Évités par Marinelord** : tagués **`Light Infantry`** malgré leur armure ! |
| **Destroyer Lourd Lokhust** ⭐ | **T3** (Cit III + Crypte) | `60` / `6` | 2 200 / **Arm 7** | **CORE ANTI-CHAR T3.** Base `Enmitic` (28 DPS, AP 9, Portée 65) → **ACHETER `Gauss Destructor` (`20 Dom`) = ~145 DPS brut anti-véhicule (480 / 3.31s, AP 9, Portée 65) !** Toujours derrière un écran de Spectres ; reculer (`R`) si mêlée/Outriders approchent. |
| **Maraudeur Canoptek** *(Doomstalker)* ⭐ | **T4** (Cit IV + Fonderie) | `110` / `8` | 4 000 / **Arm 9** | **S-TIER ANTI-CHAR LATE GAME.** **Portée 70**, **AP 9**, **~124,6 DPS vs véhicules** (Doomsday Blaster ×1.5 veh + Twin Gauss). Hard-counter `Redemptor`, `Terminators`, `Gorkanaut`. Protéger des plongeurs mêlée. |
| **Monolithe** | **T4** (Cit IV) | `120–130` / `12` | **8 500 / Arm 9–10** | **⚠️ PAS UN TUEUR DE CHARS !** Son `Particle Whip` (113 DPS, AP 10) a un **malus `×0.5` contre véhicules, monstres et structures**. À sortir uniquement en stalemate T4 pour le **Portail d'Éternité** (TP Réserve sur le front — énorme post-nerf Translocation) + Matrice mobile. |
| **Écharde C'tan (Dragon)** | **T4** (Cit IV, max 1) | `150` / `15` | **10 000 / Arm 6** | **Finisher haut risque.** Seulement **Armure 6** et lance Portée 40 / AP 6 (`×2` veh ; mêlée AP 10). **Contré par `Repulsor Executioner`, `Skorpius Disintegrator`, `Knight Castellan` !** Préférer `Lokhusts + Maraudeur` tant que l'ennemi a des gros canons AT. |

---

## 4. Les 2 Plans de Jeu Pro (1v1 & 2v2)

### A. Build Principal 1v1 — Meta Marinelord (Top-3 / Post-Patch 1)
1. **0:00 – 2:30 (Opener Universel)** :
   - Lance upgrade `Scarabées` + **2x Scarabées** (3–4 total ; envoie 1 Scarabée **scouter à 1:45** sur un flanc).
   - Pose **2x Convergences** direct (puis enchaîne jusqu'à ~5, bien espacées `+4/+7`, cachées derrière murs si ennemi agressif).
   - **Guerriers de départ au CENTRE** (ancre) + **EMPILER les 2 Pylônes Sentinelles ensemble** au centre (~45s CD, téléportables).
2. **~2:30 – 4:00 (Fast Citadelle II)** :
   - Clique **Citadelle II (`15 Dom`)** *(sauf vs Orks : ajoute +1–2 Guerriers + 4 Scarabées d'abord)*.
   - Dès T2 fini : **STOP les upgrades T1**, lance **`Expansion implacable` (+50 % rayon)** + les **2 upgrades `Traqueurs`**.
3. **~4:00 – 9:00 (Core S-Tier)** :
   - **`3x Traqueurs` MAX** + **`Fonderie Canoptek`** (recherches 0 coût : `Armure → Régén → Prod`) → **`Spectres Canopteks`** (variante validée de Saussette : `1 Traqueur → 1 Spectre → 2 Traqueurs`, très propre vs SM/Mirror !).
   - **1re Galerie de Résurrection** tunée sur **`Spectres`** → **`Chronomancien`** (attaché aux Guerriers).
   - Groupes simples : **`[1]` Spectres + Chrono devant**, **`[2]` Traqueurs (+ Lokhusts) derrière**. Si tous tes Spectres meurent, **recule tes tireurs vers tes Pylônes** pendant les 15–20s de respawn !
4. **Dès sortie du Chronomancien / `+60–70 Dom/min` (T3 & Closing)** :
   - Clique **`Citadelle III` (`55 Dom`)** + garde **5–6 Convergences en zone safe**.
   - **Si 2+ véhicules/Dreadnoughts/Skorpius/Battlewagons** → pose `Crypte des Destroyers` → **2–5x `Destroyers Lourds Lokhust` + upgrade `Gauss Destructor` (`20 Dom`)**.
   - **Finis la game en T3** si tu es devant ! Passe `Citadelle IV` (`Maraudeur` anti-char / `Monolithe` siège) **uniquement** si la partie bloque au-delà de 20–25 min.

### B. Variante « Attrition Guerriers » (Salty Scarab — si grosse pression early)
- Monte à `+50–70 Dom/min` avec Convergences → **3x `Guerriers Nécrons` upgradés** + `Chronomancien` (`Chronométron` + `Cynosure`) + Galerie (Scarabées early → Guerriers/Spectres) → pivot `Immortels` (AP 6) ou `Traqueurs + Spectres`.

### C. Adaptation Spéciale 2v2
- **Fast Citadelle II à ~2:30** (dès 2–3 Convergences + 2 Scarabées) → **`Expansion implacable` immédiate** → spam **10–15+ Convergences** en continu (car chacune ne donne que ~1–2 Dom/min en 2v2 !).
- Étends tes Convergences vers le **côté sûr de ton allié** (ou envoie une **Arachnyde poser un `Pylône Tombeau` chez ton allié** vers 8–10 min sur les cartes scindées pour peindre sa moitié de map + TP défensif).
- **Mode Victory Points (1v1 & 2v2)** : conteste les objectifs dès **4:00–5:00** avec Scarabées + Spectres + Pylônes empilés (ne jamais laisser l'ennemi prendre 100+ VP d'avance !).

---

## 5. Les 4 Matchups 1v1 (Synthèse Post-Patch 1)

| Matchup | Menaces Post-Patch 1 | Ta Réponse Gagnante |
| :--- | :--- | :--- |
| **vs Space Marines** | • `Outriders + Bike Chaplain / Plasma Captain` (snipe pylônes/nœuds)<br>• `Hammerfall Bunker` + `Drop Pods` (Bikerushownz Dec 14)<br>• `Bladeguard` (50 % invuln), `Gladiator Reaper`, `Dreadnoughts`, `Repulsors`<br>• **`Precognition` 0 CP** & **`Cluster Bombs` 3.0s** ! | • **2 Pylônes Sentinelles empilés** (détruisent Outriders) + `Protocol Relay II` sur nœud clé.<br>• **Spectres** bloquent motos & dives ; **Traqueurs (Portée 90)** snipe Chaplain/Captain ; **Chrono (`Aeonstave`) ignore les 50 % invuln des Bladeguards !**<br>• **Ne jamais charger Bladeguards en mêlée** ; écarte les Traqueurs contre Cluster Bombs 3s.<br>• Dès Armoury/Dreadnoughts/Repulsors → **Citadelle III + 3–5x `Lokhust Lourds` (`Gauss Destructor`)** (puis `Maraudeur` T4 si besoin). |
| **vs Orks** *(S-Tier Ladder)* | • Rush **`Beast Snaggas` + `Thump Guns` (stance Ranged)** + `Warboss` (`Shokk Rifle` + taunt)<br>• `Squighog Boyz`, `Wurrboy` AoE, **`Deffkoptas`** (volants immunes mêlée)<br>• `Gunwagons` / `Battlewagons` / `Deff Dreads`<br>• **`Rok Drop` & `Bomb Squigs` 3.0s** + base-race 2e Boss Bunker. | • **Retarde Citadelle II de 45s** : **2–3 Guerriers + 4 Scarabées** qui bloquent ses **Gretchin** sur chantiers/Waaagh! Banners + déclenchent Bomb Squigs.<br>• **2 Pylônes empilés** + **Spectres** au CàC sur les `Beast Snaggas` Ranged.<br>• **Ne JAMAIS combattre pendant Max Waaagh!** (recule sur Matrice + `Chronométron` + `Gravity Pulse` 360s) ; focus **`Wurrboy`**.<br>• `Immortels` + Pylônes contre `Deffkoptas`.<br>• **Crypte des Destroyers dès ~10–11 min** → **2–3x `Lokhust Lourds` (`Gauss Destructor`)** prêts avant ses Battlewagons ! Écarte l'infanterie (Rok Drop 3s). |
| **vs AdMech** *(Co-Tier A)* | • *Ruststalkers nerfés (`AP 4`, `-70 %` veh)* → nouvelle meta **`Kataphron Breachers` (x4)** + **`Electro-Priests` (`-6 Armure` AoE)** + **`Ironstriders` (Lv 5)** + **`Skorpius` (Lv 7)**<br>• **Noosphère (+15 %/niv, +150 % au Lv 10)** + **Voidshield Endgame** (Turin). | • **Harass early du `Datasmith`** avec tes Scarabées (gèle sa Noosphère !).<br>• **NE PAS rester passif sur 20 % de map** : envoie tes **Spectres casser ses `Cogitator Relays` / `Altars`** sur les côtés pour couper la Noosphère !<br>• **Ne pas rester en purs Guerriers** contre Breachers → **`3x Traqueurs`** (snipe Electro-Priests avant le CàC) + **`Immortels` (AP 6)**.<br>• Dès Lv 5/7 (`Ironstriders` / `Skorpius`) → **3–5x `Lokhust Lourds` (`Gauss Destructor`)** + `Maraudeur` T4. **Jamais d'Écharde** dans des Skorpius ! |
| **Mirror Nécrons** | • Course à la Matrice & aux **Power Nodes** (`Power Crucibles`)<br>• **Seigneur Skorpekh** (dive mêlée, ne peut pas Retreat)<br>• **Spectres + Traqueurs** ennemis qui cassent tes Convergences. | • **Scarabées** sur Power Nodes + snipe Convergences adverses ; premier à **Citadelle II + `Expansion implacable`** gagne la map.<br>• **3x Traqueurs** (focus son Skorpekh/Chrono + TP défensif) + **Spectres** dans *sa* backline (**Hyperphase à 30 % PV**).<br>• En miroir Chrono, **`Channel Aeonstave` ignore l'invuln save du Chrono adverse**.<br>• Garde **5–6 Convergences cachées** ; ajoute `Lokhusts` / `Maraudeur` en T3/T4 contre Rôdeurs/Maraudeurs. |
