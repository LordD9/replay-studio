import type { ReactNode } from "react";
import type { Messages } from "./en";

/** Before a colon and around « guillemets ». */
const NBSP = "\u00a0";
/** Before ; ! and ?. */
const NNBSP = "\u202f";

export const fr: Messages = {
  app: {
    name: "Replay Studio",
    nav: "Principale",
    matches: "Parties",
    settings: "Réglages",
    language: "Langue",
  },
  common: {
    loading: "Chargement",
    unknown: "Inconnu",
    unknownDate: "Date inconnue",
    none: "–",
    vs: "vs",
    you: "Vous",
    ai: "IA",
    dismiss: "Fermer",
    notifications: "Notifications",
    errorTitle: "Un problème est survenu",
    retry: "Réessayer",
  },
  notFound: {
    title: "Page introuvable",
    body: "Cette page n’existe pas, ou elle a été déplacée.",
    action: "Toutes les parties",
  },
  auth: {
    title: "Jeton d’accès requis",
    body: (variable: ReactNode) => (
      <>
        {"Ce serveur demande un jeton. C’est la valeur de "}
        {variable}
        {" sur le serveur. Il reste dans ce navigateur."}
      </>
    ),
    refused: "Le serveur a refusé le jeton enregistré. Saisissez-le à nouveau.",
    token: "Jeton",
    save: "Enregistrer le jeton",
    desktopTitle: "Accès refusé",
    desktopRefused: "Le serveur a refusé le jeton.",
    desktopFix: "Changez-le dans les réglages.",
  },
  outcome: { win: "Victoire", loss: "Défaite", incomplete: "Inachevée" },
  tone: { good: "Bien joué", info: "Note", warn: "Attention", critical: "Critique" },
  importance: {
    low: "Escarmouche",
    medium: "Combat",
    high: "Combat majeur",
    spoken: { low: "faible", medium: "moyenne", high: "forte" },
    described: (label: string, range: string, level: string) =>
      `${label}, ${range}, importance ${level}`,
  },
  time: {
    range: (from: string, to: string) => `de ${from} à ${to}`,
  },
  list: {
    title: "Parties",
    game: "Jeu",
    allGames: "Tous les jeux",
    columns: {
      date: "Date",
      game: "Jeu",
      map: "Carte",
      mode: "Mode",
      players: "Joueurs",
      outcome: "Résultat",
      duration: "Durée",
      fights: "Combats",
    },
    stats: {
      label: "Votre bilan",
      record: "Victoires / défaites",
      winRate: "Taux de victoire",
      averageDuration: "Durée moyenne",
      topFaction: "Faction favorite",
      over: (count: number) => (count === 1 ? "Sur 1 partie" : `Sur ${String(count)} parties`),
      played: (count: number) => (count === 1 ? "1 partie" : `${String(count)} parties`),
    },
    empty: {
      title: "Aucune partie pour l’instant",
      desktop:
        "Lancez une partie multijoueur de Dawn of War IV. Replay Studio l’envoie dès qu’elle se termine, puis son enregistrement une fois le jeu fermé.",
      server: (file: ReactNode) => (
        <>
          {"Envoyez le "}
          {file}
          {" de Dawn of War IV au serveur. Il l’analyse et les parties apparaissent ici."}
        </>
      ),
      where: (folder: ReactNode) => (
        <>
          {"Sous Windows, le journal se trouve dans "}
          {folder}
          {`. Le jeu l’écrase à chaque lancement${NBSP}: envoyez-le après la partie.`}
        </>
      ),
    },
  },
  match: {
    back: "Toutes les parties",
    unknownMap: "Carte inconnue",
    unknown: "Jeu ou partie inconnus.",
    game: "Jeu",
    mode: "Mode",
    date: "Date",
    duration: "Durée",
    team: (team: string) => `Équipe ${team}`,
    scoreboard: "Tableau des scores",
  },
  recording: {
    region: "Enregistrement",
    none: "Pas encore d’enregistrement.",
    noneHint: "La vidéo de cette partie s’affichera ici une fois l’enregistrement envoyé.",
    stage: { raw: "d’origine", cut: "découpé", compressed: "compressé", copied: "copié" },
    raw: `Traitement de l’enregistrement${NBSP}: conversion en MP4. En attendant, il se lit tel quel si votre navigateur prend ce format en charge.`,
    cut: `Traitement de l’enregistrement${NBSP}: compression. Il se lit déjà.`,
    failed: (kept: string, reason: string) =>
      `Traitement interrompu, lecture du fichier ${kept}${NBSP}: ${reason}`,
    fullscreen: "Plein écran",
    keys: `Espace${NBSP}: lecture ou pause. Flèches${NBSP}: 5 s en arrière ou en avant. N et P${NBSP}: chapitre suivant ou précédent.`,
    chapterPlaying: "Chapitre en cours",
    drawings: (titles: string) => `Annotations${NBSP}: ${titles}`,
  },
  timeline: {
    label: "Chronologie de la partie",
    chapters: "Chapitres du coaching",
    fights: "Combats",
    play: (label: string, from: string) => `Lire «${NBSP}${label}${NBSP}» à partir de ${from}`,
  },
  coaching: {
    title: "Coaching",
    saved: (date: string) => `Analyse enregistrée le ${date}`,
    noneTitle: "Pas encore d’analyse",
    none: (tool: ReactNode, route: ReactNode) => (
      <>
        {"Un agent en enregistre une par MCP avec "}
        {tool}
        {", ou avec "}
        {route}
        {"."}
      </>
    ),
    tabs: "Volets de l’analyse",
    chapters: "Chapitres",
    diagrams: "Schémas",
    history: "Historique",
    noChapters: "Cette analyse n’a pas de chapitre minuté.",
    noDiagrams: "Cette analyse n’a pas de schéma.",
    noHistory: "Aucune analyse précédente.",
  },
  desktop: {
    welcome: "Bienvenue dans Replay Studio",
    welcomeHint: "Quatre questions, puis Replay Studio enregistre et envoie vos parties tout seul.",
    steps: {
      server: "Serveur",
      recording: "Enregistrement",
      log: "Journal du jeu",
      startup: "Démarrage",
    },
    progress: "Étapes de la configuration",
    stepOf: (step: number, total: number, name: string) =>
      `Étape ${String(step)} sur ${String(total)}${NBSP}: ${name}`,
    settingsUnreadable: (error: string) =>
      `Les réglages enregistrés sont illisibles et seront remplacés${NBSP}: ${error}`,
    back: "Retour",
    next: "Suivant",
    finish: "Terminer",
    starting: "Démarrage",
    settingsTitle: "Réglages",
    version: (version: string) => `Replay Studio ${version}`,
    save: "Enregistrer",
    saving: "Enregistrement",
    saved: "Enregistré.",
    display: "Affichage",
    languageHint: "Les parties, cartes et factions gardent les noms affichés par le jeu.",
  },
  mode: {
    title: `Où conserver vos parties${NNBSP}?`,
    local: "Sur ce PC",
    localHint: "Tout tourne ici. Idéal pour un joueur seul.",
    remote: "Sur mon serveur maison",
    remoteHint: "Ce PC enregistre et envoie. Le serveur Replay Studio conserve les parties.",
    address: "Adresse du serveur",
    addressExample: "http://homeserver:17420",
    token: "Jeton",
    tokenNone: "REPLAY_STUDIO_TOKEN du serveur",
    tokenSaved: "Enregistré. Tapez-en un autre pour le remplacer.",
    tokenHint:
      "Le jeton est conservé dans le Gestionnaire d’identification Windows, jamais dans un fichier.",
    tokenEnvironment: "REPLAY_STUDIO_TOKEN est défini sur ce PC et passe avant.",
    test: "Tester la connexion",
    testing: "Test en cours",
    waiting:
      "En attente du serveur. Un serveur en veille peut mettre jusqu’à 2 minutes à se réveiller.",
  },
  verdict: {
    ok: "Connecté. Le serveur accepte le jeton.",
    unauthorized: "Le serveur a refusé le jeton. Recopiez REPLAY_STUDIO_TOKEN depuis le serveur.",
    unreachable: (reason: string) =>
      `Rien ne répond à cette adresse. Vérifiez l’adresse et que le serveur est allumé. (${reason})`,
    timeout: (seconds: number) =>
      `Le serveur n’a pas répondu en ${String(seconds)} secondes. S’il se met en veille, il démarre peut-être encore${NBSP}: réessayez dans une minute.`,
    notReplayStudio: (status: number) =>
      `Quelque chose répond à cette adresse, mais ce n’est pas un serveur Replay Studio (HTTP ${String(status)}). Vérifiez le port et le chemin.`,
  },
  nvidia: {
    title: "Enregistrement avec NVIDIA App",
    record: "Enregistrer mes parties JcJ",
    looking: "Recherche de NVIDIA App",
    ready: "NVIDIA App est prête à enregistrer.",
    silent: "NVIDIA App ne répond pas.",
    silentHint: `Replay Studio lance et arrête l’enregistrement pour vous. Activez ceci une fois${NBSP}:`,
    howTo: [
      "Ouvrez NVIDIA App, puis ses paramètres.",
      "Dans Fonctionnalités, activez la superposition en jeu.",
      "Activez l’accès au serveur MCP.",
    ],
    withoutIt: "Sans cela, les parties sont tout de même envoyées, sans vidéo.",
    checkAgain: "Vérifier à nouveau",
    gallery: "Dossier où NVIDIA App enregistre les vidéos",
    browse: "Parcourir",
  },
  log: {
    title: "Journal de Dawn of War IV",
    hint: "Replay Studio lit les parties dans le journal que le jeu écrit. Rien ne touche au jeu.",
    label: "Player.log",
    found: "Journal du jeu trouvé.",
    missing: `Pas encore de journal ici. Le jeu l’écrit à son premier lancement${NBSP}: c’est normal sur un PC neuf.`,
  },
  startup: {
    title: "Démarrer avec Windows",
    launch: "Lancer Replay Studio à l’ouverture de session",
    launchHint: "Il attend dans la zone de notification et enregistre dès qu’une partie commence.",
  },
  problem: {
    server_url: "Saisissez l’adresse du serveur, par exemple http://homeserver:17420.",
    gallery: "Choisissez le dossier où NVIDIA App enregistre les vidéos.",
    player_log: "Choisissez le Player.log de Dawn of War IV.",
  },
};
