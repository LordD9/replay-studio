import type { ReactNode } from "react";
import { capitalise } from "../format";
import type { Item } from "../games";
import type { Messages } from "./en";

/** Before a colon and around « guillemets ». */
const NBSP = "\u00a0";
/** Before ; ! and ?. */
const NNBSP = "\u202f";

export const fr: Messages = {
  app: {
    name: "Replay Studio",
    nav: "Principale",
    replays: "Replays",
    settings: "Réglages",
    media: "Médias",
    mcp: "Assistant IA",
    uploads: "Envois",
    language: "Langue",
    game: "Jeu",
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
    retrying: "Nouvel essai",
  },
  errors: {
    unreachableTitle: "Le serveur ne répond pas",
    unreachable:
      "Vérifiez qu’il est allumé et que ce PC peut le joindre, puis réessayez. Un serveur en veille peut mettre jusqu’à 2 minutes à se réveiller.",
    server: `Le serveur n’a pas pu répondre. Son message${NBSP}:`,
  },
  notFound: {
    title: "Page introuvable",
    body: "Cette page n’existe pas, ou elle a été déplacée.",
    action: "Tous les replays",
  },
  auth: {
    desktopTitle: "Accès refusé",
    desktopRefused: `Le serveur a refusé le jeton de ce PC${NBSP}: il a été révoqué, ou le serveur a été réinitialisé. Reconnectez ce PC dans les réglages.`,
    desktopFix: "Reconnecter",
    desktopEnvironment: (command: ReactNode) => (
      <>
        Le serveur a refusé le jeton de ce PC. Il vient de la variable d’environnement
        REPLAY_STUDIO_TOKEN, qui passe avant le jeton obtenu par «{NBSP}Connecter{NBSP}».
        Supprimez-la dans PowerShell avec {command}, puis quittez Replay Studio depuis la zone de
        notification et relancez-le.
      </>
    ),
    username: "Nom d’utilisateur",
    password: "Mot de passe",
    newPassword: "Nouveau mot de passe",
    confirmPassword: "Confirmez le mot de passe",
    strength: {
      too_short: "8 caractères au moins.",
      weak: "Faible. Allongez-le, ou mélangez majuscules, chiffres et symboles.",
      fair: "Moyen. Quelques caractères de plus le rendent solide.",
      strong: "Solide.",
    },
    problem: {
      username: "Saisissez un nom d’utilisateur.",
      too_short: "Le mot de passe demande 8 caractères au moins.",
      mismatch: "Les deux mots de passe diffèrent.",
    },
    tooMany: (wait: string) => `Trop d’essais manqués. Réessayez dans ${wait}.`,
    tooManyLater: "Trop d’essais manqués. Réessayez plus tard.",
  },
  login: {
    title: "Connexion",
    hint: "Connectez-vous pour voir vos replays.",
    submit: "Se connecter",
    submitting: "Connexion",
    wrong: "Nom d’utilisateur ou mot de passe incorrect.",
    sessionEnded: "Votre session a pris fin. Reconnectez-vous pour reprendre où vous en étiez.",
    help: `Besoin d’aide${NNBSP}?`,
    forgot: (docker: ReactNode, plain: ReactNode) => (
      <>
        {`Mot de passe oublié${NNBSP}? Demandez à la personne qui gère le serveur. Avec Docker, elle lance `}
        {docker}
        {". Sans Docker, "}
        {plain}
        {". La commande affiche un nouveau mot de passe."}
      </>
    ),
  },
  setup: {
    title: "Créer le compte administrateur",
    hint: "Premier lancement. Ce compte possède les replays et ajoute les autres appareils.",
    bootstrap: "Jeton du serveur",
    bootstrapHint: (variable: ReactNode) => (
      <>
        {"La valeur de "}
        {variable}
        {" sur le serveur. Il ne sert que jusqu’à la création de ce compte."}
      </>
    ),
    submit: "Créer le compte",
    submitting: "Création",
    refused: "Le serveur a refusé ce jeton. Recopiez REPLAY_STUDIO_TOKEN depuis le serveur.",
    noBootstrap:
      "Ce serveur n’a pas de REPLAY_STUDIO_TOKEN. Définissez-le, redémarrez le serveur, puis revenez ici.",
    taken: "Un compte existe déjà sur ce serveur.",
    toLogin: "Se connecter",
  },
  account: {
    menu: "(compte)",
    signedInAs: "Connecté en tant que",
    password: "Changer le mot de passe",
    devices: "Appareils",
    games: "Jeux",
    logOut: "Se déconnecter",
  },
  gamesPage: {
    hint: `Les jeux que ce serveur affiche${NBSP}: la liste des replays, et le sélecteur de jeu de l’en-tête dès qu’il y en a deux. Un jeu désactivé garde ses replays.`,
    save: "Enregistrer les jeux",
    saving: "Enregistrement",
    saved: "Jeux enregistrés.",
    themeTitle: "Thème",
    themeHint:
      "L’apparence de toute l’application. Verre givre les surfaces au-dessus des couleurs néon. Sakura associe une porcelaine claire à des accents aux pétales profonds. Néon est plat et sombre. Grimdark associe charbon et os. Haute fantasy associe parchemin et tons de joyaux.",
    themeLegend: "Thème",
    themeSaved: "Thème enregistré.",
    accentTitle: "Couleur",
    accentHint:
      "La couleur que porte chaque jeu dans toute l’application. Elle s’applique dès que vous la choisissez, et le rose est la couleur par défaut.",
    accentSaved: "Couleur enregistrée.",
    accentOption: (colour: string, game: string) => `${colour}, ${game}`,
  },
  themes: {
    glass: { name: "Verre", description: "Panneaux givrés sur les couleurs néon." },
    neon: { name: "Néon", description: "Panneaux sombres et plats, accents néon." },
    grimdark: {
      name: "Grimdark",
      description: "Surfaces charbon, texte os et couleurs héraldiques atténuées.",
    },
    "high-fantasy": {
      name: "Haute fantasy",
      description: "Surfaces parchemin, accents joyaux et titres gravés.",
    },
    sakura: {
      name: "Sakura",
      description: "Panneaux en porcelaine claire et accents aux pétales profonds.",
    },
  },
  accents: {
    pink: "Rose",
    gold: "Or",
    blue: "Bleu",
    green: "Vert",
    red: "Rouge",
    violet: "Violet",
  },
  password: {
    title: "Changer le mot de passe",
    hint: "Les autres navigateurs connectés à ce compte sont déconnectés. Les jetons des appareils restent valables.",
    current: "Mot de passe actuel",
    submit: "Changer le mot de passe",
    submitting: "Changement",
    wrong: "Le mot de passe actuel est incorrect.",
    done: "Mot de passe changé.",
  },
  devices: {
    title: "Appareils",
    hint: "Chaque PC ou script qui envoie des replays a son propre jeton. Un jeton révoqué cesse de marcher aussitôt.",
    add: "Ajouter un appareil",
    addHint:
      "Pour un script ou l’agent en ligne de commande. L’app Windows reçoit son jeton quand vous la connectez.",
    addFromBrowser: "Pour ajouter un appareil, connectez-vous au serveur depuis un navigateur.",
    name: "Nom de l’appareil",
    nameExample: "PC de jeu",
    nameMissing: "Donnez un nom à l’appareil.",
    adding: "Ajout",
    created: (date: string) => `Créé le ${date}`,
    lastUsed: (date: string) => `Utilisé le ${date}`,
    neverUsed: "Jamais utilisé",
    revoke: "Révoquer",
    revokeNamed: (name: string) => `Révoquer ${name}`,
    revokeConfirm: (name: string) =>
      `Révoquer ${name}${NNBSP}? Son jeton cesse de marcher aussitôt${NBSP}: il ne peut plus envoyer de replay tant que vous ne l’ajoutez pas à nouveau. Les replays déjà envoyés restent.`,
    cancel: "Annuler",
    revokeYes: "Révoquer le jeton",
    revoking: "Révocation",
    revokedToast: (name: string) => `${name} révoqué.`,
    revokedTitle: "Révoqués",
    revokedBadge: "Révoqué",
    revokedOn: (date: string) => `Révoqué le ${date}`,
    emptyTitle: "Aucun appareil",
    empty: "L’app Windows s’ajoute ici quand vous la connectez à ce serveur.",
    token: {
      title: (name: string) => `Jeton pour ${name}`,
      warning: "Copiez-le maintenant. Il ne sera plus jamais affiché.",
      label: "Jeton de l’appareil",
      copy: "Copier",
      copied: "Jeton copié.",
      copyFailed: "La copie a échoué. Sélectionnez le jeton et copiez-le à la main.",
      done: "Terminé",
    },
  },
  mcp: {
    title: "Assistant IA",
    hint: "Connectez un assistant IA à Replay Studio par MCP. Il peut lister vos replays, en lire un en entier, chercher les notes de coaching de son affrontement et enregistrer une analyse affichée sur la vidéo.",
    url: "Adresse MCP",
    copy: "Copier",
    copyUrl: "Copier l’adresse",
    copySnippet: "Copier l’extrait",
    copied: "Copié.",
    open: "Aucun jeton n’est nécessaire ici. Cette adresse ne répond que sur ce PC, tant que Replay Studio tourne.",
    createTitle: "Créer un jeton",
    createHint: "L’assistant l’envoie à chaque requête. Vous pouvez le révoquer à tout moment.",
    nameExample: "Coach IA",
    manage: "Révoquer les jetons dans Appareils",
    createElsewhere: (page: ReactNode) => (
      <>
        Un jeton est nécessaire. Créez-le depuis un navigateur sur le serveur{NBSP}: ouvrez {page}.
      </>
    ),
    setupTitle: "Configurer votre assistant",
    clients: "Assistant",
    claude: "Claude Code",
    claudeIntro: `Lancez cette commande dans un terminal${NBSP}:`,
    hermes: "Hermes",
    hermesIntro: `Ajoutez ceci à ~/.hermes/config.yaml${NBSP}:`,
    antigravity: "Antigravity",
    antigravityIntro: `Ajoutez ceci à ~/.gemini/config/mcp_config.json${NBSP}:`,
    other: "Cursor et autres",
    otherIntro: `Ajoutez ceci aux réglages MCP de votre client, par exemple .cursor/mcp.json${NBSP}:`,
    tokenPlaceholder: "<jeton>",
    replaceToken: "Remplacez <jeton> par votre jeton.",
    ask: `Demandez ensuite à votre assistant, par exemple «${NBSP}Analyse mon dernier replay${NBSP}».`,
  },
  agent: {
    title: "Modèle d’analyse",
    hint: "Une API compatible OpenAI qui accepte les images (adresse de base, modèle, clé).",
    url: "Adresse de l’API",
    urlExample: "https://api.openai.com/v1",
    model: "Modèle",
    modelExample: "gpt-4o",
    token: "Clé d’API",
    tokenStored: "Une clé est enregistrée. Laissez vide pour la conserver.",
    tokenNone: "Facultatif",
    save: "Enregistrer",
    saving: "Enregistrement",
    remove: "Retirer",
    removing: "Retrait",
    saved: "Modèle d’analyse enregistré.",
    removed: "Modèle d’analyse retiré.",
    invalid: "Saisissez une adresse http:// ou https:// et un modèle.",
    forbidden: "Seule une personne connectée à l’interface web peut modifier ceci.",
  },
  analysis: {
    button: "Analyser avec le modèle d’analyse",
    running: "Analyse en cours…",
    done: "L’analyse est enregistrée.",
    failed: (reason: string, item: Item) =>
      `Le modèle n’a pas pu analyser ${item.feminine ? "cette" : "ce"} ${item.one}${NBSP}: ${reason}`,
    cost: (sent: string, received: string) => `${sent} jetons envoyés, ${received} reçus.`,
    noAgent: "Aucun modèle d’analyse n’est configuré. Ajoutez-en un sur la page Assistant IA.",
    forbidden: "Seule une personne connectée à l’interface web peut lancer une analyse.",
  },
  outcome: {
    dow4: { win: "Victoire", loss: "Défaite", incomplete: "Inachevée" },
    wow: { win: "Time", loss: "Deplete", incomplete: "Abandonnée" },
    lol: { win: "Victoire", loss: "Défaite", incomplete: "Inachevée" },
  },
  tone: { good: "Bien joué", info: "Note", warn: "Attention", critical: "Critique" },
  importance: {
    legend: {
      dow4: { low: "Escarmouche", medium: "Combat", high: "Combat majeur" },
      wow: { low: "Mineur", medium: "Notable", high: "Majeur" },
      lol: { low: "Mineur", medium: "Objectif", high: "Majeur" },
    },
    spoken: { low: "faible", medium: "moyenne", high: "forte" },
    described: (label: string, range: string, level: string) =>
      `${label}, ${range}, importance ${level}`,
  },
  time: {
    range: (from: string, to: string) => `de ${from} à ${to}`,
  },
  list: {
    title: "Replays",
    result: "Résultat",
    allResults: "Tous les résultats",
    results: {
      dow4: { win: "Victoires", loss: "Défaites", incomplete: "Inachevées" },
      wow: { win: "Time", loss: "Deplete", incomplete: "Abandonnées" },
      lol: { win: "Victoires", loss: "Défaites", incomplete: "Inachevées" },
    },
    filteredEmpty: (item: Item) =>
      `${item.feminine ? "Aucune" : "Aucun"} ${item.one} avec ce résultat`,
    showAll: "Afficher tous les résultats",
    columns: {
      date: "Date",
      game: "Jeu",
      map: { dow4: "Carte", wow: "Donjon", lol: "Carte" },
      level: "Niveau",
      players: "Joueurs",
      outcome: "Résultat",
      duration: "Durée",
      fights: "Combats",
    },
    stats: {
      label: "Votre bilan",
      record: { dow4: "Victoires / défaites", wow: "Time / deplete", lol: "Victoires / défaites" },
      winRate: { dow4: "Taux de victoire", wow: "Taux de time", lol: "Taux de victoire" },
      averageDuration: "Durée moyenne",
      topFaction: {
        dow4: "Faction favorite",
        wow: "Classe favorite",
        lol: "Champion favori",
      },
      over: (count: number, item: Item) =>
        `Sur ${String(count)} ${count > 1 ? item.other : item.one}`,
      played: (count: number, item: Item) =>
        `${String(count)} ${count > 1 ? item.other : item.one}`,
      baseline: {
        toggle: "Bilan de départ",
        hint: (item: Item) =>
          `Indiquez vos victoires et défaites affichées en jeu. Les ${item.other} ${item.feminine ? "jouées" : "joués"} ensuite s’y ajoutent automatiquement.`,
        wins: "Victoires en jeu",
        losses: "Défaites en jeu",
        save: "Enregistrer",
        reset: "Réinitialiser",
        saved: "Bilan de départ enregistré.",
        cleared: "Bilan de départ effacé.",
      },
    },
    empty: {
      title: (item: Item) => `${item.feminine ? "Aucune" : "Aucun"} ${item.one} pour l’instant`,
      checkSettings: "Vérifier les réglages",
      dow4: {
        desktop: (item: Item) =>
          `Lancez un ${item.one} multijoueur de Dawn of War IV. Replay Studio l’envoie dès qu’il se termine, puis son enregistrement une fois le jeu fermé.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez le "}
            {file}
            {` de Dawn of War IV au serveur avec un jeton d’appareil. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez le "}
            {file}
            {` de Dawn of War IV au serveur. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        where: (folder: ReactNode, item: Item) => (
          <>
            {"Sous Windows, le journal se trouve dans "}
            {folder}
            {`. Le jeu l’écrase à chaque lancement${NBSP}: envoyez-le après le ${item.one}.`}
          </>
        ),
      },
      wow: {
        desktop: (item: Item) =>
          `Lancez une ${item.one} Mythique+ de World of Warcraft avec la journalisation avancée du combat activée. Replay Studio lit le journal de combat et liste les ${item.other} ici.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez le "}
            {file}
            {` de World of Warcraft au serveur avec un jeton d’appareil. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez le "}
            {file}
            {` de World of Warcraft au serveur. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        where: (folder: ReactNode) => (
          <>
            {"Sous Windows, les journaux se trouvent dans "}
            {folder}
            {`${NNBSP}. Activez la journalisation avancée du combat avant la clé.`}
          </>
        ),
      },
      lol: {
        desktop: (item: Item) =>
          `Lancez une ${item.one} de League of Legends. Replay Studio lit l’API locale Live Client Data pendant la ${item.one} et l’envoie dès qu’elle se termine.`,
        withToken: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez une capture "}
            {file}
            {` de League of Legends au serveur avec un jeton d’appareil. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        server: (file: ReactNode, item: Item) => (
          <>
            {"Envoyez une capture "}
            {file}
            {` de League of Legends au serveur. Il l’analyse et les ${item.other} apparaissent ici.`}
          </>
        ),
        where: (folder: ReactNode) => (
          <>
            {"En jeu, Riot expose l’API locale à l’adresse "}
            {folder}
            {"."}
          </>
        ),
      },
    },
  },
  match: {
    back: "Tous les replays",
    unknownMap: { dow4: "Carte inconnue", wow: "Donjon inconnu", lol: "Carte inconnue" },
    notFoundTitle: (item: Item) => `${capitalise(item.one)} introuvable`,
    notFound: (item: Item) =>
      `${item.feminine ? "Cette" : "Ce"} ${item.one} n’est pas sur le serveur. ${item.feminine ? "Elle a peut-être été supprimée" : "Il a peut-être été supprimé"}, ou le lien est faux.`,
    game: "Jeu",
    mode: "Mode",
    date: "Date",
    duration: "Durée",
    team: (team: string) => `Équipe ${team}`,
    scoreboard: "Tableau des scores",
  },
  key: {
    group: "Groupe",
    level: "Niveau de clé",
    time: "Temps",
    midKeyTitle: "Le journal commence en plein milieu de la clé",
    midKey:
      "Le jeu journalisait déjà une clé en cours. Les boss et le temps avant ce point ne sont pas dans ce journal.",
    unnamedDungeon: "Donjon inconnu",
  },
  progression: {
    tiers: "Tiers",
    tier: (tier: string) => `Tier ${tier}`,
    noTier: "Aucun tier atteint.",
    milestones: "Étapes de build",
    noMilestone: "Aucun bâtiment de production ni de recherche terminé.",
    production: (n: string) => `Production ${n}`,
    chapelBarracks: "Chapelle-caserne",
    armoury: "Arsenal",
    sanctum: "Sanctum",
    researchcenter: "Centre de recherche",
  },
  recording: {
    region: "Enregistrement",
    none: "Pas encore d’enregistrement",
    noneHint: (item: Item) =>
      `La vidéo ${item.feminine ? "de cette" : "de ce"} ${item.one} s’affichera ici une fois l’enregistrement envoyé.`,
    unplayableTitle: "La vidéo ne se lit pas",
    unplayable:
      "Le serveur connaît cet enregistrement mais n’a pas pu envoyer son fichier. Il a peut-être été déplacé ou supprimé sur le serveur.",
    stage: { raw: "d’origine", cut: "découpé", compressed: "compressé", copied: "copié" },
    raw: `Traitement de l’enregistrement${NBSP}: conversion en MP4. En attendant, il se lit tel quel si votre navigateur prend ce format en charge.`,
    cut: `Traitement de l’enregistrement${NBSP}: compression. Il se lit déjà.`,
    failed: (kept: string, reason: string) =>
      `Traitement interrompu, lecture du fichier ${kept}${NBSP}: ${reason}`,
    fullscreen: "Plein écran",
    keys: {
      title: "Raccourcis clavier",
      list: [
        ["Espace", "Lecture ou pause"],
        ["← →", `5${NBSP}s en arrière ou en avant`],
        ["N P", "Chapitre suivant ou précédent"],
      ],
    },
    drawings: (titles: string) => `Annotations${NBSP}: ${titles}`,
  },
  minimap: {
    calibrate: "Calibrer la minimap",
    region: "Calibrage de la minimap",
    help: "Cadrez la minimap du jeu : déplacez le cadre, tirez son coin pour le redimensionner. Les images de minimap du coach utilisent ce cadrage. À refaire après un changement d’échelle du HUD ou de résolution.",
    box: "Cadre de la minimap",
    handle: "Redimensionner le cadre de la minimap",
    save: "Enregistrer",
    reset: "Revenir au réglage par défaut",
    cancel: "Annuler",
    saved: "Minimap enregistrée",
    resetDone: "Minimap revenue au cadrage par défaut",
    colours: {
      legend: "Couleurs des équipes",
      help: "Fixez les couleurs d’équipe dans les options du jeu et recopiez leurs codes hexadécimaux ici, une fois pour tous les formats. Replay Studio utilise celles dont le format a besoin, par exemple Allié 1 et Ennemis 1 et 2 avec un allié et deux ennemis. Laissez les six champs vides pour ne rien préciser.",
      placeholder: "#rrggbb",
      you: "Vous",
      ally1: "Allié 1",
      ally2: "Allié 2",
      enemy1: "Ennemi 1",
      enemy2: "Ennemi 2",
      enemy3: "Ennemi 3",
      swatch: (side: string) => `${side}${NBSP}: choisir une couleur`,
      invalid: "Un code hexadécimal compte six chiffres de 0 à 9 et de A à F, comme FF2FD6.",
      missing: "Renseignez les six couleurs, ou videz-les toutes.",
      clear: "Effacer les couleurs",
      cleared: "Couleurs d’équipe effacées",
    },
  },
  attach: {
    action: "Associer une vidéo",
    suggested: (folder: ReactNode, item: Item) => (
      <>
        Une vidéo correspond à {item.feminine ? "cette" : "ce"} {item.one} dans {folder}
        {NBSP}: l’associer{NNBSP}?
      </>
    ),
    accept: "Associer",
    ignore: "Ignorer",
    queued: "Vidéo en file d’attente. Elle s’envoie une fois le jeu fermé.",
    replace: "Remplacer la vidéo",
    replaceConfirm: "La vidéo actuelle est supprimée une fois la nouvelle envoyée.",
    replacePick: "Choisir la nouvelle vidéo",
    cancel: "Annuler",
  },
  timeline: {
    label: (item: Item) => `Chronologie ${item.feminine ? "de la" : "du"} ${item.one}`,
    chapters: "Chapitres du coaching",
    chaptersRow: "Chapitres",
    fights: { dow4: "Combats", wow: "Boss", lol: "Temps forts" },
    findings: "Constats",
    play: (label: string, from: string) => `Lire «${NBSP}${label}${NBSP}» à partir de ${from}`,
    pinned: "Épinglé",
  },
  pins: {
    pinMatch: (item: Item) => `Épingler ${item.feminine ? "la" : "le"} ${item.one}`,
    unpinMatch: (item: Item) => `Désépingler ${item.feminine ? "la" : "le"} ${item.one}`,
    matchPinned: (item: Item) =>
      `${capitalise(item.one)} épinglé${item.feminine ? "e" : ""}. La rétention ${item.feminine ? "la" : "le"} garde en entier.`,
    matchUnpinned: (item: Item) => `${capitalise(item.one)} désépinglé${item.feminine ? "e" : ""}.`,
    pinMoment: "Épingler ce moment",
    momentPinned: (range: string) => `${range} épinglé. La rétention le garde.`,
    unpin: (range: string) => `Désépingler ${range}`,
    unpinned: (range: string) => `${range} désépinglé.`,
    list: "Moments épinglés",
    hint: "Un moment épinglé n’est jamais réduit ni supprimé.",
  },
  thinning: {
    thinned:
      "La rétention n’a gardé que les combats importants et vos moments épinglés. La lecture saute le reste.",
    droppedTitle: "Enregistrement supprimé",
    dropped:
      "La rétention a supprimé cet enregistrement avec l’âge. Le journal reste, avec une image de chaque combat.",
    shots: "Combats supprimés",
    shot: (at: string) => `Image à ${at}`,
  },
  storage: {
    hint: "Les enregistrements rapetissent avec l’âge. Les moments épinglés et les journaux ne sont jamais supprimés.",
    usage: "Utilisé",
    uploaded: "Envoyé",
    kept: "Gardé",
    savedBytes: "Économisé",
    savedShare: (share) => `${share} de l’envoi`,
    ofQuota: (quota) => <>sur {quota}</>,
    retention: "Rétention",
    fullDays: "Vidéo entière pendant",
    fullDaysHint: "Jours après l’envoi.",
    spansImportance: "Puis garder",
    spansDays: "Jusqu’à",
    spansDaysHint: "Pas moins que la vidéo entière.",
    lateImportance: "Au-delà",
    keep: {
      high: "Combats majeurs seulement",
      medium: "Tous les combats sauf les escarmouches",
      low: "Tous les combats, escarmouches comprises",
      pins: "Moments épinglés seulement",
    },
    quotaLabel: "Quota disque en Go",
    quotaHint:
      "Vide pour aucun. Quota dépassé, les enregistrements non épinglés les plus anciens sont réduits d’abord, puis supprimés.",
    invalid: {
      days: "Les délais sont des nombres entiers de jours.",
      order: "Le second délai ne doit pas être plus court que le premier.",
      quota: "Le quota est un nombre positif de Go, ou vide pour aucun.",
    },
    globalTitle: "Tous les jeux",
    globalHint: `Un seul quota pour les dossiers de tous les jeux ensemble${NBSP}: enregistrements, images et journaux. La base de données n’est pas comptée.`,
    globalQuotaLabel: "Quota disque de tous les jeux en Go",
    globalQuotaHint:
      "Vide pour aucun. Quota dépassé, les enregistrements non épinglés les plus anciens, tous jeux confondus, sont réduits d’abord, puis supprimés.",
    globalOverQuota:
      "Au-delà du quota global même après le prochain passage. Le reste est épinglé, récent ou un journal, donc rien d’autre n’est supprimé.",
    globalSaved: "Réglages de stockage enregistrés pour tous les jeux.",
    saveGlobal: "Enregistrer le quota",
    save: "Enregistrer",
    saving: "Enregistrement",
    saved: (game: string) => `Réglages de stockage enregistrés pour ${game}.`,
    next: "Prochain passage",
    nextFrees: (size) => (
      <>
        Prochain passage{NBSP}: libère {size}
      </>
    ),
    nothing: "Rien à libérer.",
    overQuota:
      "Au-delà du quota même après le prochain passage. Le reste est épinglé, récent ou un journal, donc rien d’autre n’est supprimé.",
    action: { thin: "Réduire", drop: "Supprimer" },
    reason: (rule: "age" | "quota" | "global_quota", days: number) =>
      rule === "age"
        ? `${String(days)}${NBSP}jours`
        : rule === "quota"
          ? "au-delà du quota"
          : "au-delà du quota global",
    match: (id: string, item: Item) => `${capitalise(item.one)} ${id}`,
  },
  media: {
    title: "Médias",
    hint: "Les enregistrements que ce serveur reçoit, ce qu’il en fait et la place qu’ils prennent.",
    tabs: "Vues des médias",
    receptions: "Réceptions",
    processing: "Traitement",
    storage: "Stockage",
    noReceptions: "Aucun envoi ces 7 derniers jours",
    noReceptionsHint: "Un enregistrement apparaît ici dès qu’un PC commence à l’envoyer.",
    from: (device: string) => `Depuis ${device}`,
    unknownDevice: "Depuis un navigateur ou le jeton du serveur",
    received: "Reçu",
    rate: "Débit",
    lastChunk: "Dernier morceau",
    noChunk: "Aucun pour l’instant",
    finished: "Terminé",
    state: {
      receiving: "En réception",
      stalled: "Bloqué",
      complete: "Terminé",
      failed: "Échoué",
    },
    stalled:
      "Aucun morceau depuis 2 minutes ou plus. Le PC est peut-être éteint, en veille ou en jeu, et reprendra là où il s’est arrêté.",
    progress: (match: string) => `Envoi de ${match}`,
    waitingForGame: "Le jeu tourne sur ce PC. Le traitement reprend dès sa fermeture.",
    running: "En cours",
    queue: "File d’attente",
    noProcessing: "Rien à traiter",
    noProcessingHint: "Chaque nouvel enregistrement est découpé, puis compressé s’il le faut.",
    step: { cut: "Découpe", compress: "Compression", thin: "Allègement", drop: "Suppression" },
    stepOf: (step: string, match: string) => `${step} de ${match}`,
    started: "Démarré",
    queued: "En attente",
    stepFailed: (reason: string) =>
      `Échec, reprend au prochain démarrage du serveur${NBSP}: ${reason}`,
  },
  uploads: {
    title: "Envois",
    hint: "Les enregistrements que ce PC envoie au serveur. Ils partent une fois le jeu fermé.",
    pause: "Tout mettre en pause",
    resume: "Tout reprendre",
    paused: "Envois en pause. Le morceau en cours se termine d’abord.",
    pausedToast: "Envois en pause.",
    resumedToast: "Envois repris.",
    emptyTitle: "Rien à envoyer",
    empty: "Un enregistrement s’ajoute ici dès qu’il est prêt.",
    state: {
      waiting_for_game: "Attend la fermeture du jeu",
      queued: "En attente",
      uploading: "En cours d’envoi",
      paused: "En pause",
      failed: "Échoué",
      done: "Envoyé",
    },
    sent: "Envoyé",
    rate: "Débit",
    eta: "Temps restant",
    file: "Fichier",
    progress: (file: string) => `Envoi de ${file}`,
    failed: (reason: string) => `Échec, nouvel essai automatique${NBSP}: ${reason}`,
    retry: "Réessayer maintenant",
    retried: "Nouvel essai lancé.",
    remove: "Retirer",
    removeNamed: (file: string) => `Retirer ${file}`,
    removeConfirm: (file: string) =>
      `Retirer ${file} des envois${NNBSP}? Le serveur ne le recevra pas. La vidéo reste sur ce PC.`,
    removeYes: "Retirer des envois",
    cancel: "Annuler",
    removed: (file: string) => `${file} retiré des envois.`,
    see: "Voir les envois",
    line: {
      uploading: (n: number, total: number, bytes: string, eta: string | null) =>
        `Envoi ${String(n)}/${String(total)} — ${bytes}${eta === null ? "" : ` — ${eta}`}`,
      paused: (waiting: number) => `Envois en pause — ${String(waiting)} en attente`,
      waiting: (waiting: number) =>
        waiting === 1
          ? "1 envoi attend la fermeture du jeu"
          : `${String(waiting)} envois attendent la fermeture du jeu`,
    },
  },
  coaching: {
    title: "Coaching",
    saved: (date: string) => `Analyse enregistrée le ${date}`,
    noneTitle: "Pas encore d’analyse",
    none: (item: Item) =>
      `Demandez-en une à votre agent de coaching. Il lit ${item.feminine ? "cette" : "ce"} ${item.one} dans Replay Studio et y enregistre son analyse. Copiez cette demande et collez-la à l’agent${NBSP}:`,
    request: (game: string, id: string, item: Item) =>
      `Analyse ${item.feminine ? "la" : "le"} ${item.one} ${id} de ${game} dans Replay Studio et enregistre ton coaching.`,
    copyRequest: "Copier la demande",
    copied: "Demande copiée. Collez-la à votre agent.",
    copyFailed: "La copie a échoué. Sélectionnez la demande et copiez-la à la main.",
    developers: "Pour les développeurs",
    api: (tool: ReactNode, route: ReactNode) => (
      <>
        {"Un agent enregistre une analyse par MCP avec "}
        {tool}
        {". Un script peut l’envoyer avec "}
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
    diagram: {
      you: "Toi",
      ally: "Allié",
      enemy: "Ennemi",
      move: "Déplacement",
      retreat: "Repli",
      attack: "Attaque",
      legend: "Légende",
      locator: "Zone de la carte affichée",
      frame: (at: string) => `Image de la vidéo à ${at}`,
      watch: (at: string) => `Lire la vidéo à partir de ${at}`,
      summary: (title: string, groups: string, arrows: number, zones: number) =>
        `${title}. Carte avec ${String(zones)} ${zones > 1 ? "zones" : "zone"}, ${String(arrows)} ${arrows > 1 ? "flèches" : "flèche"}. Groupes${NBSP}: ${groups}.`,
      groupOf: (label: string, side: string) => `${label} (${side})`,
    },
  },
  desktop: {
    welcome: "Bienvenue dans Replay Studio",
    welcomeHint: "Cinq questions, puis Replay Studio enregistre et envoie vos replays tout seul.",
    steps: {
      games: "Jeux",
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
    failed: {
      log_upload: "L’envoi du journal de jeu a échoué",
      recorder: "L’enregistrement a échoué",
      queue: "L’envoi d’un enregistrement a échoué",
    },
    retrying: (what: string, error: ReactNode) => (
      <>
        {what}, nouvel essai automatique{NBSP}: {error}
      </>
    ),
    save: "Enregistrer",
    saving: "Enregistrement",
    saved: "Enregistré.",
    display: "Affichage",
    languageHint: "Les cartes et les factions gardent les noms affichés par le jeu.",
  },
  mode: {
    title: `Où conserver vos replays${NNBSP}?`,
    local: "Sur ce PC",
    localHint: "Tout tourne ici. Idéal pour un joueur seul.",
    remote: "Sur mon serveur maison",
    remoteHint: "Ce PC enregistre et envoie. Le serveur Replay Studio conserve les replays.",
    address: "Adresse du serveur",
    addressExample: "http://homeserver:17420",
    signIn: "Se connecter au serveur",
    signInHint:
      "Replay Studio demande au serveur un jeton pour ce PC. Votre mot de passe n’est pas conservé.",
    device: "Nom de ce PC",
    deviceExample: "PC de jeu",
    deviceHint: "Le nom de ce PC dans la liste des appareils du serveur.",
    connect: "Connecter",
    connected: "Ce PC est connecté au serveur.",
    connecting: "Connexion",
    advanced: "Avancé",
    advancedHint: "Collez un jeton d’appareil au lieu de vous connecter.",
    token: "Jeton d’appareil",
    tokenNone: "rs_…",
    tokenSaved: "Enregistré. Tapez-en un autre pour le remplacer.",
    tokenHint:
      "Le jeton est conservé dans le Gestionnaire d’identification Windows, jamais dans un fichier.",
    tokenEnvironment: "REPLAY_STUDIO_TOKEN est défini sur ce PC et passe avant.",
    environment: (command: ReactNode) => (
      <>
        Ce PC utilise la variable d’environnement REPLAY_STUDIO_TOKEN, pas un jeton obtenu par «
        {NBSP}Connecter{NBSP}». Pour vous connecter d’ici, supprimez-la dans PowerShell avec{" "}
        {command}, puis quittez Replay Studio depuis la zone de notification et relancez-le.
      </>
    ),
    test: "Tester la connexion",
    testing: "Test en cours",
    waiting:
      "En attente du serveur. Un serveur en veille peut mettre jusqu’à 2 minutes à se réveiller.",
  },
  pairing: {
    paired: (device: string) =>
      `Connecté. Ce PC s’appelle «${NBSP}${device}${NBSP}» sur le serveur.`,
    wrong: "Nom d’utilisateur ou mot de passe incorrect.",
    refused: (error: string) => `Le serveur a refusé${NBSP}: ${error}`,
    environment: `Aucun jeton créé${NBSP}: ce PC utilise la variable d’environnement REPLAY_STUDIO_TOKEN, qui passerait avant. Supprimez la variable, puis relancez Replay Studio.`,
  },
  verdict: {
    ok: "Connecté. Le serveur accepte le jeton.",
    unauthorized:
      "Le serveur a refusé le jeton. Reconnectez-vous avec votre nom d’utilisateur et votre mot de passe.",
    unreachable: (reason: string) =>
      `Rien ne répond à cette adresse. Vérifiez l’adresse et que le serveur est allumé. (${reason})`,
    timeout: (seconds: number) =>
      `Le serveur n’a pas répondu en ${String(seconds)} secondes. S’il se met en veille, il démarre peut-être encore${NBSP}: réessayez dans une minute.`,
    notReplayStudio: (status: number) =>
      `Quelque chose répond à cette adresse, mais ce n’est pas un serveur Replay Studio (HTTP ${String(status)}). Vérifiez le port et le chemin.`,
  },
  nvidia: {
    title: "Enregistrement avec NVIDIA App",
    record: "Enregistrer mes sessions JcJ",
    looking: "Recherche de NVIDIA App",
    ready: "NVIDIA App est prête à enregistrer.",
    silent: "NVIDIA App ne répond pas.",
    silentHint: `Replay Studio lance et arrête l’enregistrement pour vous. Activez ceci une fois${NBSP}:`,
    howTo: [
      "Ouvrez NVIDIA App, puis ses paramètres.",
      "Dans Fonctionnalités, activez la superposition en jeu.",
      "Activez l’accès au serveur MCP.",
    ],
    withoutIt: "Sans cela, les replays sont tout de même envoyés, sans vidéo.",
    checkAgain: "Vérifier à nouveau",
    gallery: "Dossier où NVIDIA App enregistre les vidéos",
    missed: (folder: ReactNode) => (
      <>
        Aucune vidéo du dernier replay n’a été trouvée dans {folder}. Vérifiez le dossier où NVIDIA
        App enregistre.
      </>
    ),
    browse: "Parcourir",
  },
  games: {
    title: "Vos jeux",
    hint: "Replay Studio ne surveille que les jeux choisis sur ce PC. Vous pouvez les changer dans les réglages, et un jeu désactivé garde ses replays.",
    about: {
      dow4: "Lit Player.log et enregistre vos sessions JcJ.",
      wow: "Donjons Mythique+, lus dans le journal de combat.",
      lol: "Lit l’API locale Live Client Data de Riot en jeu.",
    },
  },
  log: {
    dow4: {
      title: "Journal de Dawn of War IV",
      hint: "Replay Studio lit les replays dans le journal que le jeu écrit. Rien ne touche au jeu.",
      label: "Player.log",
      found: "Journal du jeu trouvé.",
      missing: `Pas encore de journal ici. Le jeu l’écrit à son premier lancement${NBSP}: c’est normal sur un PC neuf.`,
    },
    wow: {
      title: "Journaux de World of Warcraft",
      hint: "Replay Studio lit vos donjons Mythique+ dans les journaux que le jeu écrit dans son dossier Logs. Rien ne touche au jeu.",
      label: "Dossier Logs",
      found: "Dossier Logs trouvé.",
      missing:
        "Aucun dossier Logs trouvé. Choisissez le dossier Logs de votre installation de World of Warcraft, en général _retail_\\Logs.",
    },
    lol: {
      title: "Live Client Data de League of Legends",
      hint: "Replay Studio interroge l’API locale Live Client Data de Riot en jeu. Aucun dossier ni journal n’est nécessaire.",
      label: "Live Client Data",
      found: "Aucun dossier local requis — la lecture démarre automatiquement en jeu.",
      missing: "Aucun dossier local requis.",
    },
  },
  lol: {
    title: "Détails de la performance",
    kda: "KDA",
    kdaRatio: (ratio) => `Ratio ${ratio}`,
    kp: (share) => `${share} KP`,
    cs: "CS",
    csPerMin: (rate) => `${rate} / min`,
    csBenchmarks: "Paliers de CS",
    csAt10: "CS@10",
    csAt15: "CS@15",
    csAt20: "CS@20",
    wardScore: "Score de vision",
    phaseDeaths: "Morts par phase",
    phaseDeathsHint: "Début / Milieu / Fin",
    objectives: "Objectifs",
    dragons: "Dragons",
    heralds: "Héraut",
    grubs: "Larves",
    barons: "Baron",
    turrets: "Tourelles",
    itemTimings: "Timing des objets",
    noItems: "Aucun objet complet enregistré.",
  },
  startup: {
    title: "Démarrer avec Windows",
    launch: "Lancer Replay Studio à l’ouverture de session",
    launchHint: "Il attend dans la zone de notification et enregistre dès qu’un jeu démarre.",
  },
  problem: {
    games: "Choisissez au moins un jeu.",
    server_url: "Saisissez l’adresse du serveur, par exemple http://homeserver:17420.",
    sign_in: "Connectez-vous d’abord au serveur, ou collez un jeton d’appareil sous Avancé.",
    gallery: "Choisissez le dossier où NVIDIA App enregistre les vidéos.",
    player_log: "Choisissez le Player.log de Dawn of War IV.",
    wow_logs: "Choisissez le dossier Logs de World of Warcraft.",
  },
};
