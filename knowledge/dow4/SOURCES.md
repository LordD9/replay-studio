# 07 — Journal d'Audit (v1 → v2), Points à Vérifier & Catalogue Pro

> *Audit forensique complet réalisé le **15 décembre 2026** sur l'ensemble des 10 fichiers v1 (10 déc. matin) et `catalog.json`.*

---

## 1. Erreurs & Contradictions Corrigées (v1 → v2)

| # | Erreur / Contradiction dans l'ancienne base (v1) | Vérité vérifiée (v2 — Patch 1, Build `27288060`) |
| :-: | :--- | :--- |
| 1 | **Tout le Patch 1 (10 déc.) absent** : base figée sur Hotfix 1.0.5/1.0.6. | Patch 1 intégré intégralement (confirmé dernier build live au 15 déc. 2026). |
| 2 | **`Sicarian Ruststalkers` = `6 AP`**, fondent véhicules & QG (`COACHING_MASTER_GUIDE`, `pro-matchups-turin`, PDF). | **Nerfés en Patch 1** : `1400 → 1200` (-14 %), **`AP 6 → 4`**, **`×0.3` véhicules (-70 %)**, **`×0.2` structures (-71 %)**, coût `300/35` Stage 1 & `280/30` Stage 2. |
| 3 | **Nécrons `Translocation`** : *"Téléporte partout où l'on a la vision"* (`necrons-and-admech.md`). | **Nerfé en Patch 1** : destination **strictement limitée à l'intérieur d'une Matrice alliée**. |
| 4 | **PV des QG obsolètes** + base-snipes T1/T2 traités comme win-condition courante. | **+50 % PV sur tous les QG** (`Chapter Keep 15k`, `Forgeshrine/Bossbunka 12k`, `Tomb Citadel 12k/15.75k/19.5k/24k`). |
| 5 | **Stratagèmes Patch 1 absents** (`Gravity Pulse`, `Precognition`, alertes 3s). | `Gravity Pulse` **`200s → 360s`** (avec friendly fire) ; `Precognition` SM **`4 → 0 CP`** ; alertes **`Rok Drop` / `Bomb Squig` / `Cluster Bombs` → `3.0s`**, `Orbital` → `4.5s`. |
| 6 | **Contradiction Power Nodes Nécrons** : `"-10 % multiplicatif"` (`necrons-and-admech`) vs `"2 Power Nodes = -50 %"` (`COACHING_MASTER_GUIDE` & `deep-mechanics`). | **`"2 Power Nodes = -50 %"` est FAUX.** Tests terrain : `~-10 %` multiplicatif par `Power Crucible` (`Skorpekh Lord 56 → 45 [2] → 37 [4]`), cap max rapporté `-50 %` (3 Power Nodes maxés / 6–7+ Crucibles). |
| 7 | **`Canoptek Doomstalker` (`Maraudeur Canoptek`)** noté **T3** dans le PDF (vs T4 dans `necrons-and-admech`). | **Confirmé T4** (`Citadelle IV` + `Fonderie Canoptek`, `110 Dom`, Armure 9, Portée 70, AP 9). |
| 8 | **`Destroyer Lourd Lokhust`** : tier manquant dans MetaBot + upgrade `Gauss Destructor` non documenté. | **Confirmé T3** (`Citadelle III` + `Crypte`, `60 Dom`) + **`Gauss Destructor` (`20 Dom`) = ~145 DPS brut anti-véhicule** (vs 28 DPS de base !). |
| 9 | **`Monolithe`** présenté comme closer universel sans mention du malus véhicules. | **`Particle Whip` a un malus `×0.5` vs véhicules, monstres et structures** → rôle = Portail d'Éternité + ancre Matrice, PAS tueur de chars. |
| 10 | **`Écharde C'tan`** présentée comme anti-tank invincible. | Seulement **Armure 6** & lance Portée 40 / AP 6 → **contré par `Repulsor Executioner`, `Skorpius Disintegrator`, `Knight Castellan`**. |
| 11 | **Commandants Nécrons** : confusion sur un prétendu *Tétrarque / Overlord* jouable en MP. | Seulement **2 Commandants MP** : **`Chronomancien` (`45 Dom`)** et **`Seigneur Skorpekh` (`60 Dom`)**. |
| 12 | **`Singularity` (F3)** présenté comme stratagème officiel Nécron. | Surnom communautaire pour **`Gravity Pulse` (`9 CP`, `360s`, friendly fire)**. Les 4 stratagèmes officiels sont `Gravity Pulse`, `Translocation Science`, `Solar Pulse`, `Remastered Efficiency`. |
| 13 | **`Power Matrix` `+20 % dégâts`** présenté comme actif. | Codé dans les fichiers mais **rapporté buggé (`0 %` en jeu)** ; les vrais buffs fiables sont **`-20 %` temps de renfort** + regen hors combat. |
| 14 | **Économie 2v2 / 3v3 quasi absente** (provoquant des faux diagnostics de placement de Convergences). | Ajout complet : scaling de map (`~1–2 Dom/min` par Convergence en 2v2), **partage de revenu 50 % (2v2) / 66,7 % (3v3)** (`1 Dom ≈ 32.5 Req`), **upkeep strictement personnel**, fast Citadelle II → `Relentless Expansion`. |
| 15 | **4 builds Nécrons & 2 builds Orks contradictoires** empilés dans 10 fichiers chronologiques. | Restructuré en **8 modules canoniques Single Source of Truth** avec hiérarchie claire (Post-Patch 1 > Launch). |
| 16 | **`catalog.json` pollué** : 4 vidéos d'autres jeux (**DoW1, Soulstorm, DoW2, DoW3**) + 8 chaînes vides + 16+ vidéos pro récentes absentes. | `catalog.json` nettoyé (0 vidéo hors-jeu) et enrichi avec le catalogue post-Patch 1. |

---

## 2. Points Mineurs à Vérifier en Jeu (Transparence Totale)

Ces quelques valeurs n'étant pas publiées en clair dans les patch notes officiels ni dataminées de façon unanime, elles sont signalées pour un test rapide en escarmouche :
1. **Power Crucible exact sur Patch 1** : confirmer si 1 Power Node accueille 1 ou 3 Crucibles et le % exact affiché (`-10 %` multiplicatif vs `-5,56 %` / `-16,67 %` cap `-50 %`).
2. **Bug `+20 % dégâts` de la Power Matrix** : vérifier en infobulle en jeu si le Patch 1 a silencieusement corrigé le `0 %` ou non.
3. **Galerie de Résurrection — `Rôdeur du Triarcat`** : confirmer visuellement au survol des 10 icônes de la Galerie laquelle des 11 unités non-épiques est absente (Marinelord cite le Rôdeur).
4. **Valeurs exactes Hotfix 1.0.5** : % exacts avant/après de `Timesplitter Mantle`, `Autodivinator`, `Cantic Thrallnet`, `Directed Binharic Entanglement` (seul `Litany` `×10 → ×2` vs véhicules est dataminé).
5. **Seuils exacts des tranches de Resource Decay** (`10 % / 33 % / 66 %` au-delà de `300 Req/min`) et équivalent éventuel sur la Dominion Nécron.

---

## 3. Outils de Données Live (Références Rapides)
- **`dawnofcalc.com`** : DPS exacts, Armure, AP, PV, coûts wargear et calculs TTK (règle des 8 %).
- **`dow4codex.com`** (*DoW4 Field Manual*) : Tier lists 1v1 Post-Patch 1, builds pro (Salty Scarab, etc.), matrices de contres, guides 2v2.
- **`dow4tactics.wiki`** : Mécaniques économiques, taxe 2v2/3v3, refund 50 %, Decay.
- **`buildorderhq.com`** & **`metabot.gg`** / **`th.gl`** : Arbres tech, timelines `mm:ss` et calculateurs d'upkeep.

---

## 4. Nouveaux Contenus Vidéo Pro Intégrés (9 – 15 Déc. 2026)

| Chaîne | Titre Exact | Date | Focus / Apport Clé |
| :--- | :--- | :---: | :--- |
| **MarineLorD** | *Top-Tier Necron Build Order!* | 10 déc. | Core Marinelord `3x Deathmarks + Wraiths + Chronomancer`, Hyperphase 30 %. |
| **MarineLorD** | *LADDER RUSH DAY 2 (TOP 30 WORLD) Necron vs Necron !* | 11 déc. | Mirror Nécron Post-Patch 1 : fast Citadelle II + `Relentless Expansion`, Wraiths dive, discipline Matrice. |
| **The Salty Scarab** | *Dawn of War 4 Ranked is Broken, So I Found the Counter* | 9–10 déc. | Contre Nécron anti-Ork Beast Snaggas (4 Scarabs sur Gretchin/Banners + Pylônes). |
| **The Salty Scarab** | *I Trapped a Pro Player in a 35-Minute Necron Nightmare* | 10 déc. | Masterclass attrition/VP Nécron late-game & Galerie de Résurrection. |
| **Bikerushownz** | *Dawn of War 4 How to Beat Necrons as Space Marines!* | 14 déc. | **Clé pour mains Nécrons** : Outriders + Plasma Captain + Hammerfall Bunker drops sur base Nécron. |
| **Bikerushownz** | *DAWN OF WAR 4 – NEW PATCH! THE BEST 1V1 YOU'VE EVER SEEN?! VORTIX VS BIKERUSHOWNZ!* | 13 déc. | 1v1 très haut niveau Post-Patch 1 (VortiX vs Bikerushownz), tempo & input lag corrigé. |
| **Bikerushownz** | *DAWN OF WAR 4 BIKERUSHOWNZ NECRONS vs TURIN'S MECHANICUS! \| Ranked PvP* | 11 déc. | Matchup direct Nécrons vs AdMech Post-Patch 1. |
| **Turin** | *The Most FORBIDDEN Admech Tech In DOW4 \| VOIDSHIELD ENDGAME* | 12–13 déc. | Meta AdMech post-nerf Ruststalkers : Relais Noosphère + Voidshield Endgame. |
| **Turin** | *Dawn of War 4 Multiplayer: Input Lag Fixed? Mechanicus PVP STREAM* | 12 déc. | Tests Post-Patch 1 input lag & AdMech ranked. |
| **uThermal** | *SC2 Pro Dominates With Necrons In Dawn Of War 4 Ranked* & *I Was Wrong About Space Marines...* | 10–12 déc. | Faille QG unique Nécron + réévaluation SM Post-Patch 1. |
| **Anthonyontv** | *Rank 1 Adeptus Mechanicus Dawn Of War 4* | Déc. 2026 | Blueprint #1 AdMech (Double Altar, Kataphrons, anti-Nécron). |
| **WreakingHavoc** | *TERMINATORS ARE C TIER?! \| Top 5 Space Marine Player's Tier List \| Dawn of War IV* | Post-1.0.5/P1 | Bladeguard & Outriders S-Tier vs Terminators C-Tier. |
| **Noob Nath** | *Dawn of War 4 - Top 5 Space Marine Player Ranks The BEST Space Marine Units* | Post-Patch 1 | Validation Bladeguard / Gladiator Reaper / économie SM. |
| **ZenOvermind** | *Space Marine Tier List After 75 Games* & *Company Master Sanctuary Build vs Orks* | Post-Patch 1 | Données ladder 75 games + build anti-Ork SM. |
| **RektbyProtoss** | *Rank 1 Ork Guide & Gameplay* & *Rank 1 Ork vs El Bandido (Ad Mech)* | Déc. 2026 | Build #1 Ork : 3x Gretchin → Beast Snaggas Thump Guns Ranged → Warboss Shokk Rifle. |
| **nogioski** | *Dawn of War 4 Beginner Ork Guide by Rank 1 Ork* | Déc. 2026 | Timings exacts Banners / Listenin' Shack / skip Sluggas. |
| **RTS_Papercut** | *Dawn of War 4 Faction Tier List After The First Patch* | Post-Patch 1 | Synthèse meta post-10 déc. (Orks S-Tier, +50 % QG, nerf Ruststalkers). |
| **WintergamingTV** | *The Best Unit in Dawn of War 4 (It's Not What You Think)* | 11 déc. | Efficacité par coût Post-Patch 1. |
| **Frenzy Herald** | *GLORY TO THE OMNISSIAH! Adeptus Mechanicus faction tier list in Dawn of War 4* | 11 déc. | Reclassement AdMech post-nerf Ruststalkers. |
| **Beastyqt** | *Beasty Tries Out Orks For The First Time in DoW4...* | 13 déc. | Lecture RTS pro du tempo Ork Post-Patch 1. |
| **ThatAverageIdiot / Solo-Brit / Costin Gaming** | *Outriders & Counters* / *Noosphere +150 %* / *Electro-Priests -6 Armor Shred* | 9–12 déc. | Breakpoints Outriders, scaling Noosphère +15 %/niv, combo `-6 Armure`. |
