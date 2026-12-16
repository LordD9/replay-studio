# 01 — Mécaniques Fondamentales, Maths de Combat & Économie

> *Source de vérité unique sur les règles du moteur de jeu (consolidé : `dawnofcalc.com`, `dow4codex.com`, `dow4tactics.wiki`, `metabot.gg`, datamines Reddit, Zerkovich, ItalianSpartacus, N7 SHARK, Dawn Of War Central).*

---

## 1. Maths de Combat Exactes

### A. Formule `Armor` vs `Armor Penetration (AP)` — « La Règle des 8 % »
- L'armure est plafonnée à **10**. Il n'y a **pas d'armure directionnelle**.
- Si `AP >= Armor` → **100 % des dégâts** (la sur-pénétration `AP > Armor` ne donne **aucun** bonus).
- Si `Armor > AP` → **-8 % de dégâts par point d'écart** (plafond de réduction à `-80 %` / plancher `10–20 %`) :
  $$\text{Réduction} = \min(10,\ \max(0,\ \text{Armor} - \text{AP})) \times 8\%$$
  - Écart de 3 pts (ex. `AP 3` vs `Armor 6`) = **-24 % dégâts**.
  - **Impact du shred d'armure** : retirer 2 à 6 points d'armure (ex. `Electro-Priests` `-5` + `Vanguards` `-1`, ou `Skorpekh Lord` `-2`) multiplie massivement le DPS de l'infanterie bas-AP.
- **Pièges de catégorie (`Armor Type`)** : la valeur d'armure ne définit **pas** la catégorie !
  - `Lychguard` (*Factionnaires*) = **`Light`** malgré une grosse armure.
  - `Outriders` et `Squig Hog Boyz` = **`Heavy Infantry`** (PAS `Vehicle` !).
  - `Deffkoptas` = **`Flying Infantry`** (**immunes à la mêlée**).
  - `Canoptek Doomstalker` (*Maraudeur*) = **`Vehicle`**.

### B. Pénalités de Mouvement, Mêlée & `Melee Lock`
- **Tir en mouvement** : **-30 % dégâts** (70 % d'efficacité) pour les unités autorisées à tirer en bougeant.
- **Tir dans un corps-à-corps actif** : **-30 % dégâts** (70 % d'efficacité).
- **Spécialistes mêlée** : ne subissent que **70 %** des dégâts de mêlée entrants.
- **`Melee Lock` (Tarpitting)** : engager un tireur ennemi au CàC l'empêche de tirer + effet aimant (seule la `Retreat` (`R`) libère proprement).
- **DPS affiché** = DPS total des modèles vivants (perdre 2/5 modèles = -40 % DPS instantané). Le soin hors combat ne régénère que les modèles vivants.
- **`Invulnerable Save`** : % de chance d'annuler totalement une attaque (ex. `Bladeguard Veterans` **50 %**, `Chronomancer` **40 %** base, `Terminators` **15 %**, `Kataphrons` **10 %**). Certaines armes (`Aeonstave` du Chronomancien) **ignorent** les invuln saves.
- **Chantiers vulnérables** : les bâtiments **en cours de construction** subissent des **dégâts bonus** → toujours focus les chantiers et snipe le bâtisseur.

### C. Couvert (`Cover`), Garnison & `Sync Kills`
- **Couvert directionnel (barricades/ruines)** : partage **50 %** des dégâts à distance entrants entre l'unité et l'obstacle, **avant** le calcul Armor/AP. Annulé par le flanc ou la mêlée.
- **Unité furtive à couvert** : **-80 %** dégâts à distance avant Armor/AP.
- **Garnison (bâtiments)** : couvert 360°.
- **Contres au couvert** : **Flamers** et **Grenades** ignorent le couvert (**100 % dégâts** dans un bâtiment) ; **`Solar Pulse`** (Nécrons) annule le couvert ennemi.
- **Exception Nécrons** : **les Nécrons n'utilisent PAS le couvert du tout.**
- **Piège des `Sync Kills`** : une unité ou un héros en animation de *Sync Kill* est **figé et incapable de bouger ou `Retreat`** → reculer manuellement un héros *low HP* juste avant le coup fatal !

### D. Retraite (`Retreat`), Vétérance & Remboursement 50 %
- **Retraite (`R`)** : réduit les dégâts subis de **-30 %**, fuit vers le bâtiment de prod éligible le plus proche.
  - **Annulation** : flèche **rouge** = verrouillée ; dès qu'elle passe **jaune**, on peut **annuler la retraite** pour arrêter l'escouade en sécurité.
- **Vétérance (10 rangs max)** : conservée au renfort, perdue au wipe complet.
  - **Général (Orks, AdMech, Nécrons)** : **+10 % PV max / rang** (jusqu'à **×2 PV** au rang 10).
  - **Space Marines** : **+10 % PV** + **+5 % dégâts / rang** (jusqu'à +50 %) + meilleur `Armor of Contempt`.
  - **Orks bonus** : aux rangs **3 et 6**, les escouades de mobs gagnent aussi des **modèles supplémentaires** !
- **Remboursement 50 % à la mort (`Unit Loss Refund`)** : mécanique **globale par défaut en Ranked/MP** (réglage *High* = **50 % du coût de base** de l'escouade détruite remboursé ; les upgrades de wargear ne sont PAS remboursés). Poursuivre un fuyard pour forcer le wipe reste rentable, mais le perdant récupère la moitié du coût brut.
- **`Auto-Reinforce`** (clic droit sur Reinforce) : **toujours le couper** dans un combat perdu (sinon ça vide la Requisition en boucle) et sur les unités gratuites Max Waaagh!.

---

## 2. Économie, Break-Even, Upkeep & 2v2/3v3

### A. Revenus de Départ & Break-Even des Points de Réquisition
- **Départ & HQ** :
  - **SM / Orks / AdMech** : départ `400 Req / 0 Power` ; revenu HQ non taxé = **`310 Req/min` & `15 Power/min`**.
  - **Nécrons** : départ `20–30 Dominion` ; revenu HQ = **`~24.6 Dominion/min`**.
- **Requisition Points** (`+65 Req/min` par niveau, jusqu'à `260/min` au T3 — **1 point T3 = 4 points nus**) :
  - **SM `Auspex Shrine`** : T1 `50 Req` (**46 s**, meilleur break-even du jeu) ; T2 `70/30` (tourelle Gatling, ~65 s) ; T3 `100/40` (Las Talon AT, 92 s).
  - **Orks `Listening Shack`** : T1 `100 Req / 10 Pow` (**armé dès T1**, **92 s**) ; T2 `200/10` (~3 min) ; T3 `300/30` (~4m40, défensif).
  - **AdMech `Sensorium`** : T1 `150 Req / 10 Pow` (**138 s** — uniquement sur points sûrs !), renforce la Noosphère.
  - **Nécrons `Protocol Relay`** : point nu `+4 Dom/min`, upgrades `+2/min` (**break-even 7m30s → NE JAMAIS upgrader pour l'éco !** Uniquement T2 pour la tourelle Tesla défensive / verrouiller un point clé).
- **Asymétrie défensive critique** :
  - Un bâtiment sur **Requisition** empêche la capture tant qu'il tient (mais le perdre ruine l'investissement → **zéro *panic build*** sous pression).
  - Un **Power Node** (`+15 Pow/min` base + 3 générateurs `150 Req` = `+45 Pow/min` max) **n'a AUCUNE protection anti-capture** et **transfère ses générateurs GRATUITEMENT** à l'ennemi s'il le capture → toujours le garder (tourelles 0 upkeep / `War Banners`).

### B. Upkeep, Resource Decay & Recherches Gratuites
- **Upkeep payé par escouade, PAS par modèle** : une escouade à 1/5 en base coûte le même upkeep (`24–32 Req/min`) qu'à 5/5. Les unités en **Réserve** paient toujours leur upkeep ; les **fortifications = 0 upkeep**.
- **Seuil Upkeep & Resource Decay (Requisition)** :
  - Au-delà de **`300 Req/min`**, l'excédent subit des tranches de taxe marginale progressives (**`10 %`**, **`33 %`**, **`66 %`**).
  - Dépasser **`70 %` de la capacité de Supply** déclenche des pénalités d'upkeep croissantes (plancher dur à **`50 Req/min`**).
- **Recherches gratuites (`0 Req / 0 Power / 0 Dom`)** : coûtent uniquement du temps, **ne bloquent pas la prod** et tournent **en parallèle** dans chaque bâtiment → viser **100 % uptime**.
- **Règle d'efficacité par coût** : l'infanterie de base peu chère (`Beast Snaggas`, `Skitarii Vanguards`, `Necron Warriors`) offre plus de PV + DPS cumulé par ressource dépensée que les élites brutes — d'où la puissance du tempo early/mid.

### C. Règles Spéciales 2v2 / 3v3 (Team Games)
- **Partage forcé du revenu des nœuds (« Taxe d'équipe »)** :
  - **2v2** : capturer/améliorer un point reverse **50 %** de son revenu bonus à ton allié.
  - **3v3** : reverse **66,7 %** (**1/3** à chaque allié).
  - **Conversion Nécron ↔ Allié standard** : **`1 Dominion ≈ 32.5 Requisition`**.
- **Upkeep strictement PERSONNEL** : l'upkeep n'est **jamais** partagé entre alliés.
- **Échelle de carte Nécrons** : en 2v2/3v3, la surface totale de carte étant plus grande, chaque `Convergence of Dominion` couvre un % plus petit de la carte et génère donc **~1–2 Dom/min** (contre `~3–4` en 1v1) avant `Relentless Expansion`.

---

## 3. Contrôles, Micro & UI Clés
- **Règle d'ouverture** : unités rapides vers points éloignés, lentes vers points proches ; `Minimap + Shift + Clic droit` pour enchaîner les captures.
- **Règle *« Walk past, cap, then brawl »*** : dépasser l'escouade adverse pour lancer le cap/decap avant de se battre.
- **`Attack Move`** obligatoire pour les tireurs (jamais clic droit de mouvement brut) ; **Clic droit glissé (boîte d'attaque)** répartit automatiquement chaque unité sur son meilleur matchup d'armure.
- **Cartes d'unités** : `Shift + Clic` pour une plage, **Double-clic** pour sélectionner tous les exemplaires à l'écran / centrer la caméra.
- **Auto-cast** : clic droit sur une capacité (excellent pour grenades / buffs courts CD comme `Gaze Tesla` ou `Marshal` ; garder les gros CD et le Commander en manuel).
- **Quirk Rally Point** : ne pas poser un rally point *directement* sur un point de capture (buggé) → cliquer juste à côté.
