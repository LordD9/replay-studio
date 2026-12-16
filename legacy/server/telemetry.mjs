import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

export const FACTIONS = {
  '1': { id: '1', key: 'sm', name: 'Space Marines', short: 'SM', color: '#3b82f6', economy: 'standard' },
  '2': { id: '2', key: 'orks', name: 'Orks', short: 'Orks', color: '#22c55e', economy: 'orks' },
  '3': { id: '3', key: 'necrons', name: 'Nécrons', short: 'Nécrons', color: '#10b981', economy: 'necrons' },
  '4': { id: '4', key: 'admech', name: 'Adeptus Mechanicus', short: 'AdMech', color: '#ef4444', economy: 'standard' },
};

export const GAME_MODES = {
  0: 'Annihilation',
  1: 'Dropzone',
  2: 'Domination (VP)',
};

const ID_LABELS = {
  // Necron heroes & units
  unit_nec_chronomancuniq_default: 'Chronomancien',
  unit_nec_skorpekhlduniq_default: 'Seigneur Skorpekh',
  unit_nec_scarabs_standard_default: 'Scarabées Canoptek',
  unit_nec_warrior_gaussflayer_default: 'Guerriers Nécrons',
  unit_nec_warrior_gaussreaper: 'Guerriers Nécrons (Reaper)',
  unit_nec_immortal_gaussblaster_default: 'Immortels',
  unit_nec_deathmark_disintegrator_default: 'Traqueurs',
  unit_nec_wraith_claws_default: 'Spectres Canopteks',
  unit_nec_tristalker_heatray_default: 'Rôdeur du Triarcat',
  unit_nec_lychguard_default: 'Factionnaires',
  unit_nec_skorpekh_default: 'Destroyers Skorpekh',
  unit_nec_lokhustheavy_default: 'Destroyer Lourd Lokhust',
  unit_nec_spyder_default: 'Arachnyde Canoptek',
  unit_nec_doomstalker_default: 'Maraudeur Canoptek',
  unit_nec_monolith_default: 'Monolithe',
  unit_nec_voiddragon_default: "Écharde C'tan",

  // Space Marine heroes & units
  unit_spm_phoboscptuniq_default: 'Capitaine Phobos (Cyrus)',
  unit_spm_chaplainuniq_default: 'Chapelain',
  unit_spm_termcptuniq_default: 'Capitaine Terminator',
  unit_spm_librarianuniq_default: 'Archiviste',
  unit_spm_infiltrat_boltcarbine_default: 'Infiltrators',
  unit_spm_intercessor_boltrifle_default: 'Intercessors',
  unit_spm_asintercessor_chainswd_default: 'Assault Intercessors',
  unit_spm_asintjumppack_jump: 'Assault Intercessors (Jump)',
  unit_spm_bladeguard_default: 'Bladeguard Veterans',
  unit_spm_outrider_default: 'Outriders',
  unit_spm_dreadnoughtrdm_onsgatling_default: 'Redemptor Dreadnought',
  unit_spm_terminator_default: 'Terminators',
  unit_spm_eradicator_default: 'Eradicators',
  unit_spm_repulsor_default: 'Repulsor',

  // Ork heroes & units
  unit_ork_bbossuniq_default: 'Beastboss',
  unit_ork_wbossuniq_default: 'Warboss',
  unit_ork_gretchin_default: 'Gretchin',
  unit_ork_sluggaboyz_default: 'Slugga Boyz',
  unit_ork_shootaboyz_default: 'Shoota Boyz',
  unit_ork_snaggaboyz_default: 'Beast Snagga Boyz',
  unit_ork_squighog_default: 'Squighog Boyz',
  unit_ork_wurrboy_default: 'Wurrboy',
  unit_ork_deffkopta_default: 'Deffkoptas',
  unit_ork_deffdread_default: 'Deff Dread',
  unit_ork_gunwagon_default: 'Gunwagon',
  unit_ork_battlewagon_default: 'Battlewagon',

  // AdMech heroes & units
  unit_adm_skimarshaluniq_default: 'Skitarii Marshal',
  unit_adm_techarchuniq_default: 'Technoarcheologist',
  unit_adm_datasmith_default: 'Cybernetica Datasmith',
  unit_adm_vanguard_default: 'Skitarii Vanguards',
  unit_adm_ranger_default: 'Skitarii Rangers',
  unit_adm_ruststalker_default: 'Sicarian Ruststalkers',
  unit_adm_breacher_default: 'Kataphron Breachers',
  unit_adm_electropriest_default: 'Electro-Priests',
  unit_adm_ironstrider_default: 'Ironstrider Ballistarius',
  unit_adm_skorpius_default: 'Skorpius Disintegrator',
  unit_adm_kastelan_default: 'Kastelan Robots',

  // Necron buildings, upgrades, researches
  bdg_nec_hq_s2: 'Citadelle II',
  bdg_nec_hq_s3: 'Citadelle III',
  bdg_nec_hq_s4: 'Citadelle IV',
  bdg_nec_production1_s1: 'Convergence de Domination',
  bdg_nec_production2_s1: 'Fonderie Canoptek',
  bdg_nec_production3_s1: 'Crypte des Destroyers',
  bdg_nec_restoration_s1: 'Galerie de Résurrection',
  bdg_nec_turretsmall_gaussexterminator_s1: 'Pylône Sentinelle',
  bdg_nec_turretsmall_heatcannon_s1: 'Pylône Sentinelle (Rayon)',
  bdg_nec_powernode_corner_s1: 'Power Crucible',
  bdg_nec_powernode_edge_s1: 'Power Crucible',
  upg_nec_hq_upgrade1: 'Citadelle II',
  upg_nec_hq_upgrade2: 'Citadelle III',
  upg_nec_hq_upgrade3: 'Citadelle IV',
  upg_nec_scarabs_moremodels: 'Upgrade Scarabées (+modèles)',
  upg_nec_warrior_gaussreaper: 'Guerriers : Gauss Reaper',
  upg_nec_warrior_moremodels: 'Guerriers : +modèles I',
  upg_nec_warrior_moremodels2: 'Guerriers : +modèles II',
  upg_nec_wraith_particlecaster: 'Spectres : Particle Caster',
  upg_nec_chronomancuniq_boost_cp: 'Chrono : Auto-divinateur',
  upg_nec_chronomancuniq_attach_restorationbuff: 'Chrono : Cryptes de réanimation',
  upg_nec_turretsmall_gaussexterminator: 'Upgrade Pylône Sentinelle',
  res_nec_hq_warrior_buff: 'Recherche : Guerriers (Dégâts)',
  res_nec_powermatrix_range: 'Recherche : Expansion Implacable (+50%)',
  res_nec_canoptek_toughness: 'Recherche : Armure Canoptek',
  res_nec_productionspeed_canoptek: 'Recherche : Vitesse prod Canoptek',
  res_nec_productionspeed_destroyer: 'Recherche : Vitesse prod Destroyer',
  res_nec_restoration_bonus: 'Recherche : Réanimation Rapide',
  res_nec_restoration_veterancy: 'Recherche : Légions Immortelles (Vet 1)',
  res_nec_aoe_resistance: 'Recherche : Résistance AoE',
  res_nec_selfrepair_vehicle: 'Recherche : Auto-réparation Véhicules',
  res_nec_hq_listeningpost_damage_1: 'Recherche : Dégâts Relais',

  // SM buildings, upgrades, researches
  bdg_spm_hq_s1: 'Chapter Keep',
  bdg_spm_production1_s1: 'Chapel Barracks',
  bdg_spm_production2_s1: 'Sanctum',
  bdg_spm_production3_s1: 'Armory',
  bdg_spm_researchcenter_s1: 'Strategium',
  bdg_spm_redeployment_s1: 'Thunderhawk Relay',
  bdg_spm_listeningpost_s1: 'Auspex Shrine',
  bdg_spm_powergenerator_s1: 'Générateur',
  bdg_spm_droppod_stormbolter_s1: 'Drop Pod',
  bdg_spm_turretsmall_base_s1: 'Hammerfall / Tourelle',
  res_spm_conquerspeed_1: 'Take and Hold (+100% cap)',
  res_spm_startingunits_armor_1: 'Enhanced Physiology',
  res_spm_stealth_strength_1: 'Vanguard Tactics',
  res_spm_aoc_boost_1: 'Heroes of the Chapter (AoC)',
  res_spm_outrider_meleedamage_1: 'Devastating Charge',
  res_spm_production3_xp_buff_1: 'Armored Spearhead (Vet 1)',
};

export function humanizeId(id) {
  if (!id) return 'Inconnu';
  if (ID_LABELS[id]) return ID_LABELS[id];
  // Heuristic fallback for any unknown future unit/building/upgrade ID
  if (/lokhust/i.test(id)) return 'Destroyer Lourd Lokhust';
  if (/doomstalker/i.test(id)) return 'Maraudeur Canoptek';
  if (/monolith/i.test(id)) return 'Monolithe';
  if (/ctan|voiddragon/i.test(id)) return "Écharde C'tan";
  if (/skorpekh.*lord|skorpekhld/i.test(id)) return 'Seigneur Skorpekh';
  if (/skorpekh/i.test(id)) return 'Destroyers Skorpekh';
  if (/lychguard/i.test(id)) return 'Factionnaires';
  if (/deathmark/i.test(id)) return 'Traqueurs';
  if (/wraith/i.test(id)) return 'Spectres Canopteks';
  if (/tristalker/i.test(id)) return 'Rôdeur du Triarcat';
  if (/chronomanc/i.test(id)) return 'Chronomancien';
  if (/outrider/i.test(id)) return 'Outriders';
  if (/bladeguard/i.test(id)) return 'Bladeguard Veterans';
  if (/dreadnought/i.test(id)) return 'Redemptor Dreadnought';
  if (/repulsor/i.test(id)) return 'Repulsor';
  if (/gladiator/i.test(id)) return 'Gladiator';
  if (/ruststalker/i.test(id)) return 'Sicarian Ruststalkers';
  if (/breacher/i.test(id)) return 'Kataphron Breachers';
  if (/electropriest/i.test(id)) return 'Electro-Priests';
  if (/ironstrider/i.test(id)) return 'Ironstrider Ballistarius';
  if (/skorpius/i.test(id)) return 'Skorpius Disintegrator';
  if (/snagga/i.test(id)) return 'Beast Snagga Boyz';
  if (/squighog/i.test(id)) return 'Squighog Boyz';
  if (/gunwagon/i.test(id)) return 'Gunwagon';
  if (/battlewagon/i.test(id)) return 'Battlewagon';
  return id
    .replace(/^(unit|bdg|upg|res)_(nec|spm|ork|adm|com)_/i, '')
    .replace(/_(default|s\d+)$/i, '')
    .replace(/_/g, ' ')
    .replace(/\b\w/g, (c) => c.toUpperCase());
}

export function humanizeMap(scenarioId) {
  if (!scenarioId) return 'Carte inconnue';
  const cleaned = scenarioId
    .replace(/_(Skirmish|mp)_\d+p_\d+.*$/i, '')
    .replace(/_\d+P_\d+.*$/i, '')
    .replace(/_(dropzone|domination|annihilation)$/i, '');
  const parts = cleaned.split('_').filter(Boolean);
  const name = parts.length >= 2 ? parts[parts.length - 1] : parts[0] || scenarioId;
  return name.replace(/([a-z])([A-Z])/g, '$1 $2');
}

export function formatTime(sec) {
  const s = Math.max(0, Math.round(sec || 0));
  const m = Math.floor(s / 60);
  const r = s % 60;
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
}

function parseTimestampMs(ts) {
  if (!ts) return 0;
  // Player.log format: "12/14/2026 19:44:00" (MM/DD/YYYY HH:mm:ss in local time)
  const m = /^(\d{1,2})\/(\d{1,2})\/(\d{4})\s+(\d{1,2}):(\d{2}):(\d{2})$/.exec(String(ts).trim());
  if (m) {
    return new Date(Number(m[3]), Number(m[1]) - 1, Number(m[2]), Number(m[4]), Number(m[5]), Number(m[6])).getTime();
  }
  const d = Date.parse(ts);
  return Number.isFinite(d) ? d : 0;
}

/**
 * Parse a DoW4 Player.log (or archived log) into structured multiplayer match sessions.
 */
export function parsePlayerLog(logPath) {
  if (!logPath || !fs.existsSync(logPath)) return [];
  const raw = fs.readFileSync(logPath, 'utf8');
  const lines = raw.split(/\r?\n/);
  const sessions = new Map();

  for (let i = 0; i < lines.length; i++) {
    const m = /Telemetry Event sent:\s*(\S+)/.exec(lines[i]);
    if (!m) continue;
    const eventName = m[1];
    const nextLine = lines[i + 1];
    if (!nextLine) continue;
    const trimmed = nextLine.trim();
    if (!trimmed.startsWith('{')) continue;

    let payload;
    try {
      payload = JSON.parse(trimmed);
    } catch {
      continue;
    }

    const sid = payload.GameSessionId;
    if (!sid) continue;

    if (!sessions.has(sid)) {
      sessions.set(sid, {
        sessionId: sid,
        sourceFile: logPath,
        startedAt: null,
        startedMs: 0,
        scenarioId: null,
        mapName: null,
        matchConfig: null,
        gameMode: null,
        version: payload.Version || null,
        players: [],
        localPlayerId: null,
        result: null,
        wonEvent: null,
        resourcesCurrent: [],
        resourcesIncome: [],
        resourcesSpent: [],
        unitsProduced: [],
        unitsKilled: [],
        structuresBuilt: [],
        structuresDestroyed: [],
        upgradesFinished: [],
        researchesFinished: [],
        pointsCaptured: [],
      });
    }

    const s = sessions.get(sid);
    if (payload.PlayerId && !s.localPlayerId) s.localPlayerId = payload.PlayerId;

    switch (eventName) {
      case 'multiplayer_game_started': {
        s.startedAt = payload.Timestamp;
        s.startedMs = parseTimestampMs(payload.Timestamp);
        s.scenarioId = payload.ScenarioId;
        s.mapName = humanizeMap(payload.ScenarioId);
        s.matchConfig = payload.MatchConfig || '1v1';
        s.version = payload.Version || s.version;
        if (payload.Players) {
          try {
            const arr = typeof payload.Players === 'string' ? JSON.parse(payload.Players) : payload.Players;
            s.players = arr.map((p) => {
              const props = p.Properties || {};
              const f = FACTIONS[String(props.Faction)] || { id: String(props.Faction || '?'), key: 'unknown', name: 'Inconnue', short: '?', color: '#94a3b8', economy: 'standard' };
              return {
                userId: p.UserId,
                slot: p.SlotOrderId,
                isAi: Boolean(p.IsAi),
                team: String(props.Team || '?'),
                factionId: f.id,
                factionKey: f.key,
                factionName: f.name,
                factionShort: f.short,
                factionColor: f.color,
                economy: f.economy,
                heroId: props.FactionHero || '',
                heroName: props.FactionHero ? humanizeId(props.FactionHero) : '',
              };
            });
          } catch {
            // ignore malformed players JSON
          }
        }
        break;
      }
      case 'multiplayer_current_resources':
        s.resourcesCurrent.push({
          t: Number(payload.MissionGameTime || 0),
          req: Number(payload.Requisition || 0),
          pow: Number(payload.Power || 0),
          dom: Number(payload.Dominion || 0),
          waaagh: Number(payload.Waaaagh || 0),
          cp: Number(payload.CommandPoints || 0),
        });
        break;
      case 'multiplayer_income_earned_resources':
        s.resourcesIncome.push({
          t: Number(payload.MissionGameTime || 0),
          req: Number(payload.Requisition || 0),
          pow: Number(payload.Power || 0),
          dom: Number(payload.Dominion || 0),
          waaagh: Number(payload.Waaaagh || 0),
        });
        break;
      case 'multiplayer_spent_resources':
        s.resourcesSpent.push({
          t: Number(payload.MissionGameTime || 0),
          req: Number(payload.Requisition || 0),
          pow: Number(payload.Power || 0),
          dom: Number(payload.Dominion || 0),
        });
        break;
      case 'multiplayer_unit_produced':
        s.unitsProduced.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
          entityId: payload.EntityId,
          rating: Number(payload.Rating || 0),
        });
        break;
      case 'multiplayer_unit_killed':
        s.unitsKilled.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
          entityId: payload.EntityId,
          rating: Number(payload.Rating || 0),
        });
        break;
      case 'multiplayer_structure_built':
        s.structuresBuilt.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
          entityId: payload.EntityId,
        });
        break;
      case 'multiplayer_structure_destroyed':
        s.structuresDestroyed.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
          entityId: payload.EntityId,
        });
        break;
      case 'multiplayer_upgrade_finished':
        s.upgradesFinished.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
          entityId: payload.EntityId,
        });
        break;
      case 'multiplayer_research_finished':
        s.researchesFinished.push({
          t: Number(payload.MissionGameTime || 0),
          id: payload.Identifier,
          name: humanizeId(payload.Identifier),
        });
        break;
      case 'multiplayer_resource_point_captured':
        s.pointsCaptured.push({
          t: Number(payload.MissionGameTime || 0),
          pos: payload.Position || '',
        });
        break;
      case 'multiplayer_won':
        s.wonEvent = { t: Number(payload.MissionGameTime || 0), timestamp: payload.Timestamp };
        break;
      case 'match_result':
        s.result = payload;
        s.gameMode = GAME_MODES[payload.game_mode] || `Mode ${payload.game_mode}`;
        if (!s.scenarioId && payload.match_map) {
          s.scenarioId = payload.match_map;
          s.mapName = humanizeMap(payload.match_map);
        }
        break;
    }
  }

  return [...sessions.values()].map(enrichSession);
}

/**
 * Compute derived stats, resource curves, build order, and auto-detected Fight Windows [start..end].
 */
export function enrichSession(s) {
  // Tag local player
  let localPlayer = s.players.find((p) => p.userId === s.localPlayerId) || null;
  if (!localPlayer && s.players.length > 0) {
    // Infer from produced units prefix
    const firstId = s.unitsProduced[0]?.id || s.structuresBuilt[0]?.id || '';
    const inferredKey = firstId.includes('_nec_') ? 'necrons'
      : firstId.includes('_spm_') ? 'sm'
      : firstId.includes('_ork_') ? 'orks'
      : firstId.includes('_adm_') ? 'admech' : null;
    if (inferredKey) localPlayer = s.players.find((p) => p.factionKey === inferredKey) || null;
  }

  if (localPlayer && s.result?.heros_chosen && !localPlayer.heroId) {
    localPlayer.heroId = s.result.heros_chosen;
    localPlayer.heroName = humanizeId(s.result.heros_chosen);
  }

  const players = s.players.map((p) => ({
    ...p,
    isLocal: localPlayer ? p.userId === localPlayer.userId : false,
  }));

  const localTeam = localPlayer?.team || null;
  const allies = players.filter((p) => !p.isLocal && localTeam && p.team === localTeam);
  const enemies = players.filter((p) => !localTeam || p.team !== localTeam);

  // Duration
  const lastEventT = Math.max(
    s.result?.MissionGameTime || 0,
    s.wonEvent?.t || 0,
    s.resourcesCurrent[s.resourcesCurrent.length - 1]?.t || 0,
    s.unitsKilled[s.unitsKilled.length - 1]?.t || 0,
    0
  );

  // Outcome
  let outcome = 'incomplete';
  if (s.result?.player_match_outcome) {
    outcome = String(s.result.player_match_outcome).toLowerCase() === 'win' ? 'win' : 'loss';
  } else if (s.wonEvent) {
    outcome = 'win';
  }

  // Economy curve (combine current + income/min rate + spent/min rate)
  const economyType = localPlayer?.economy || 'necrons';
  const curve = [];
  let prevIncT = 0;
  for (let i = 0; i < s.resourcesCurrent.length; i++) {
    const cur = s.resourcesCurrent[i];
    const inc = s.resourcesIncome[i] || { req: 0, pow: 0, dom: 0, waaagh: 0, t: cur.t };
    const sp = s.resourcesSpent[i] || { req: 0, pow: 0, dom: 0, t: cur.t };
    const dt = Math.max(1, cur.t - prevIncT);
    prevIncT = cur.t;
    const perMin = 60 / dt;
    curve.push({
      t: Math.round(cur.t),
      dom: Math.round(cur.dom * 10) / 10,
      domRate: Math.round(inc.dom * perMin * 10) / 10,
      domSpentRate: Math.round(sp.dom * perMin * 10) / 10,
      req: Math.round(cur.req),
      reqRate: Math.round(inc.req * perMin),
      reqSpentRate: Math.round(sp.req * perMin),
      pow: Math.round(cur.pow),
      powRate: Math.round(inc.pow * perMin),
      waaagh: Math.round(cur.waaagh),
    });
  }

  // Macro KPIs
  let maxBankDom = 0;
  let maxBankReq = 0;
  let peakDomRate = 0;
  let peakReqRate = 0;
  let bankingSeconds = 0;
  const bankingWindows = [];
  let bankWinStart = null;

  for (let i = 0; i < curve.length; i++) {
    const pt = curve[i];
    const dt = i > 0 ? Math.min(30, Math.max(1, pt.t - curve[i - 1].t)) : 6;
    if (pt.dom > maxBankDom) maxBankDom = pt.dom;
    if (pt.req > maxBankReq) maxBankReq = pt.req;
    if (pt.domRate > peakDomRate) peakDomRate = pt.domRate;
    if (pt.reqRate > peakReqRate) peakReqRate = pt.reqRate;

    const isBanking = economyType === 'necrons' ? pt.dom >= 70 : pt.req >= 650;
    if (isBanking) {
      bankingSeconds += dt;
      if (bankWinStart === null) bankWinStart = pt.t;
    } else if (bankWinStart !== null) {
      if (pt.t - bankWinStart >= 25) {
        bankingWindows.push({ start_s: bankWinStart, end_s: pt.t, duration_s: pt.t - bankWinStart });
      }
      bankWinStart = null;
    }
  }
  if (bankWinStart !== null && curve.length > 0) {
    const endT = curve[curve.length - 1].t;
    if (endT - bankWinStart >= 25) {
      bankingWindows.push({ start_s: bankWinStart, end_s: endT, duration_s: endT - bankWinStart });
    }
  }

  // Exact Citadel timings (Necrons) & equivalent T2/T3 tech timings (SM, Orks, AdMech)
  const citadelTimings = {
    II: s.upgradesFinished.find((u) => u.id === 'upg_nec_hq_upgrade1')?.t ?? null,
    III: s.upgradesFinished.find((u) => u.id === 'upg_nec_hq_upgrade2')?.t ?? null,
    IV: s.upgradesFinished.find((u) => u.id === 'upg_nec_hq_upgrade3')?.t ?? null,
  };

  const findFirstTime = (arr, re) => {
    const hit = arr.find((x) => re.test(x.id || ''));
    return hit ? Math.round(hit.t) : null;
  };
  const techTimings = {
    T2:
      citadelTimings.II !== null
        ? Math.round(citadelTimings.II)
        : findFirstTime(s.structuresBuilt, /bdg_(spm|ork|adm)_production2/i) ??
          findFirstTime(s.upgradesFinished, /upg_(spm|ork|adm)_hq_upgrade1/i),
    T3:
      citadelTimings.III !== null
        ? Math.round(citadelTimings.III)
        : findFirstTime(s.structuresBuilt, /bdg_(spm|ork|adm)_production3/i) ??
          findFirstTime(s.upgradesFinished, /upg_(spm|ork|adm)_hq_upgrade2/i),
  };

  // Unified chronological build order
  const buildOrder = [
    ...s.unitsProduced.map((e) => ({ t: Math.round(e.t), kind: 'unit', id: e.id, name: e.name, rating: e.rating })),
    ...s.structuresBuilt.map((e) => ({ t: Math.round(e.t), kind: 'building', id: e.id, name: e.name })),
    ...s.upgradesFinished.map((e) => ({ t: Math.round(e.t), kind: 'upgrade', id: e.id, name: e.name })),
    ...s.researchesFinished.map((e) => ({ t: Math.round(e.t), kind: 'research', id: e.id, name: e.name })),
    ...s.pointsCaptured.map((e) => ({ t: Math.round(e.t), kind: 'capture', id: 'cap', name: 'Point capturé' })),
  ].sort((a, b) => a.t - b.t);

  // Automatic Fight Window Detector [start_s .. end_s] from real combat loss clusters!
  const combatEvents = [
    ...s.unitsKilled.map((e) => ({ t: e.t, kind: 'unit_lost', name: e.name, rating: e.rating || 1, id: e.id })),
    ...s.structuresDestroyed
      .filter((e) => !/^bdg_com_/.test(e.id || ''))
      .map((e) => ({ t: e.t, kind: 'building_lost', name: e.name, rating: 4, id: e.id })),
  ].sort((a, b) => a.t - b.t);

  const rawClusters = [];
  for (const ev of combatEvents) {
    const prev = rawClusters[rawClusters.length - 1];
    if (prev && ev.t - prev.lastT <= 28) {
      prev.lastT = ev.t;
      prev.events.push(ev);
    } else {
      rawClusters.push({ firstT: ev.t, lastT: ev.t, events: [ev] });
    }
  }

  // Note: Player.log MissionGameTime aligns ~offset from recording start (LaunchSequence -> game start ~45-85s)
  // We store both exact MissionGameTime AND estimate recording offset when video is paired!
  const fights = rawClusters
    .filter((c) => c.events.length >= 2 || c.events.some((e) => e.rating >= 6 || e.kind === 'building_lost'))
    .map((c, idx) => {
      const unitsLost = c.events.filter((e) => e.kind === 'unit_lost');
      const bldLost = c.events.filter((e) => e.kind === 'building_lost');
      const totalRating = c.events.reduce((acc, e) => acc + (e.rating || 1), 0);
      const startGame = Math.max(0, Math.round(c.firstT - 14));
      const endGame = Math.round(c.lastT + 8);
      const severity = totalRating >= 20 || unitsLost.length >= 4 ? 'critical'
        : totalRating >= 10 || unitsLost.length >= 2 ? 'major' : 'skirmish';
      const summaryNames = [...new Set(c.events.map((e) => e.name))].slice(0, 3).join(', ');
      return {
        id: `fight_${idx + 1}`,
        index: idx + 1,
        gameStart_s: startGame,
        gameEnd_s: endGame,
        duration_s: Math.max(15, endGame - startGame),
        unitsLostCount: unitsLost.length,
        buildingsLostCount: bldLost.length,
        totalRating,
        severity,
        label: `Fight #${idx + 1} (${formatTime(startGame)}–${formatTime(endGame)}) • ${unitsLost.length} unité(s), ${bldLost.length} bât. — ${summaryNames}`,
        events: c.events.map((e) => ({ t: Math.round(e.t), kind: e.kind, name: e.name })),
      };
    });

  // Automatic Macro Diagnosis flags (100% local, 0 LLM tokens!)
  const autoFlags = [];
  if (economyType === 'necrons') {
    if (bankingSeconds >= 60) {
      autoFlags.push({
        severity: bankingSeconds >= 180 ? 'critical' : 'warn',
        title: `Banking Domination (>= 70 Dom) : ${formatTime(bankingSeconds)} cumulées`,
        detail: `Pic en banque : ${Math.round(maxBankDom)} Dom (${bankingWindows.length} fenêtre(s) prolongée(s)).`,
      });
    } else if (lastEventT >= 360) {
      autoFlags.push({
        severity: 'good',
        title: `Zéro banking excessif (max ${Math.round(maxBankDom)} Dom)`,
        detail: 'Ressources dépensées proprement en continu.',
      });
    }
    if (citadelTimings.II !== null) {
      autoFlags.push({
        severity: citadelTimings.II <= 250 ? 'good' : 'warn',
        title: `Citadelle II terminée à ${formatTime(citadelTimings.II)}`,
        detail: citadelTimings.II <= 250 ? 'Timing propre.' : 'Un peu tardif vs plan standard (~2:30–3:30).',
      });
    }
    if (lastEventT >= 720 && citadelTimings.III === null) {
      autoFlags.push({
        severity: 'critical',
        title: 'Jamais passé Citadelle III',
        detail: `Match de ${formatTime(lastEventT)} resté en Citadelle II (0 accès Lokhust Lourds).`,
      });
    } else if (citadelTimings.III !== null) {
      autoFlags.push({
        severity: 'good',
        title: `Citadelle III terminée à ${formatTime(citadelTimings.III)}`,
        detail: 'Accès Destroyers Lourds Lokhust débloqué.',
      });
    }
    if (s.researchesFinished.length <= 2 && lastEventT >= 600) {
      autoFlags.push({
        severity: 'warn',
        title: `Seulement ${s.researchesFinished.length} recherche(s) gratuite(s) terminée(s)`,
        detail: 'Les recherches coûtent 0 ressource et tournent en parallèle.',
      });
    }
  } else {
    if (bankingSeconds >= 60) {
      autoFlags.push({
        severity: bankingSeconds >= 180 ? 'critical' : 'warn',
        title: `Banking Réquisition (>= 650 Req) : ${formatTime(bankingSeconds)}`,
        detail: `Pic en banque : ${Math.round(maxBankReq)} Req.`,
      });
    }
  }

  return {
    sessionId: s.sessionId,
    startedAt: s.startedAt,
    startedMs: s.startedMs,
    scenarioId: s.scenarioId,
    mapName: s.mapName || 'Carte inconnue',
    matchConfig: s.matchConfig || '1v1',
    gameMode: s.gameMode || (s.scenarioId?.includes('domination') ? 'Domination (VP)' : s.scenarioId?.includes('dropzone') ? 'Dropzone' : 'Annihilation'),
    version: s.version || '1.0.7',
    outcome,
    duration_s: Math.round(lastEventT),
    localPlayer,
    players,
    allies,
    enemies,
    economyType,
    kpis: {
      unitsProduced: Math.max(s.result?.units_produced || 0, s.unitsProduced.length),
      unitsLost: s.result?.total_losses ?? s.unitsKilled.length,
      unitsKilled: s.result?.units_killed ?? null,
      vehiclesKilled: s.result?.vehicles_killed ?? null,
      structuresBuilt: s.structuresBuilt.length,
      structuresLost: s.structuresDestroyed.filter((x) => !/^bdg_com_/.test(x.id || '')).length,
      researchesFinished: s.researchesFinished.length,
      captures: s.pointsCaptured.length,
      maxBankDom: Math.round(maxBankDom),
      maxBankReq: Math.round(maxBankReq),
      peakDomRate: Math.round(peakDomRate),
      peakReqRate: Math.round(peakReqRate),
      bankingSeconds: Math.round(bankingSeconds),
      bankingWindows,
      citadelTimings,
      techTimings,
      totalReqEarned: s.result?.total_req_earned ? Math.round(s.result.total_req_earned) : null,
      totalPowEarned: s.result?.total_power_earned ? Math.round(s.result.total_power_earned) : null,
    },
    autoFlags,
    fights,
    curve,
    buildOrder,
    unitsKilled: s.unitsKilled.map((e) => ({ t: Math.round(e.t), id: e.id, name: e.name, rating: e.rating })),
    structuresDestroyed: s.structuresDestroyed.map((e) => ({ t: Math.round(e.t), id: e.id, name: e.name })),
  };
}

/**
 * Parse video filename timestamp (NVIDIA ShadowPlay format: `... YYYY.MM.DD - HH.MM.SS.xx.mp4`)
 */
export function parseVideoStartMs(filename, fallbackMtimeMs = 0) {
  const m = /(\d{4})\.(\d{2})\.(\d{2})\s*-\s*(\d{2})\.(\d{2})\.(\d{2})/.exec(filename);
  if (m) {
    return new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]), Number(m[4]), Number(m[5]), Number(m[6])).getTime();
  }
  return fallbackMtimeMs;
}

export function getDefaultPlayerLogPath() {
  const home = os.homedir();
  const winNative = path.join(home, 'AppData', 'LocalLow', 'KingArt GmbH', 'DawnOfWar4', 'Player.log');
  if (process.platform === 'win32' && fs.existsSync(winNative)) return winNative;

  // Check Wine / Proton prefixes (Linux, SteamOS, macOS CrossOver/Whisky)
  const relSuffix = path.join('AppData', 'LocalLow', 'KingArt GmbH', 'DawnOfWar4', 'Player.log');
  if (process.env.WINEPREFIX) {
    const wpUsers = path.join(process.env.WINEPREFIX, 'drive_c', 'users');
    if (fs.existsSync(wpUsers)) {
      for (const u of fs.readdirSync(wpUsers)) {
        const cand = path.join(wpUsers, u, relSuffix);
        if (fs.existsSync(cand)) return cand;
      }
    }
  }

  const steamRoots = [
    path.join(home, '.steam', 'steam', 'steamapps', 'compatdata'),
    path.join(home, '.local', 'share', 'Steam', 'steamapps', 'compatdata'),
    path.join(home, '.var', 'app', 'com.valvesoftware.Steam', '.local', 'share', 'Steam', 'steamapps', 'compatdata'),
  ];
  for (const root of steamRoots) {
    if (!fs.existsSync(root)) continue;
    try {
      for (const appId of fs.readdirSync(root)) {
        const cand = path.join(root, appId, 'pfx', 'drive_c', 'users', 'steamuser', relSuffix);
        if (fs.existsSync(cand)) return cand;
      }
    } catch {
      // ignore permission errors
    }
  }

  if (process.platform === 'darwin') {
    const macNative = path.join(home, 'Library', 'Application Support', 'KingArt GmbH', 'DawnOfWar4', 'Player.log');
    if (fs.existsSync(macNative)) return macNative;
  }

  return winNative;
}

export function discoverTelemetrySources(dataDir) {
  const files = new Set();
  const liveLog = getDefaultPlayerLogPath();
  if (fs.existsSync(liveLog)) files.add(liveLog);

  const searchDirs = [
    path.join(dataDir, 'telemetry'),
    path.join(os.homedir(), '.dow4-replay-studio', 'telemetry'),
    path.join(os.homedir(), '.gemini', 'antigravity', 'scratch', 'dow4-coach', 'telemetry'),
  ];

  for (const dir of searchDirs) {
    if (!fs.existsSync(dir)) continue;
    for (const f of fs.readdirSync(dir)) {
      if (f.endsWith('.log') || f.endsWith('.telemetry.json')) {
        files.add(path.join(dir, f));
      }
    }
  }
  return [...files];
}

export function loadAllTelemetrySessions(dataDir) {
  const byId = new Map();
  const sources = discoverTelemetrySources(dataDir);
  for (const file of sources) {
    try {
      if (file.endsWith('.telemetry.json')) {
        const parsed = JSON.parse(fs.readFileSync(file, 'utf8'));
        const list = Array.isArray(parsed) ? parsed : [parsed];
        for (const item of list) {
          if (item?.sessionId) {
            const existing = byId.get(item.sessionId);
            if (!existing || (item.duration_s || 0) >= (existing.duration_s || 0)) {
              byId.set(item.sessionId, item);
            }
          }
        }
      } else {
        for (const sess of parsePlayerLog(file)) {
          const existing = byId.get(sess.sessionId);
          if (!existing || (sess.duration_s || 0) >= (existing.duration_s || 0)) {
            byId.set(sess.sessionId, sess);
          }
        }
      }
    } catch {
      // skip unreadable file
    }
  }
  return [...byId.values()].sort((a, b) => (b.startedMs || 0) - (a.startedMs || 0));
}
