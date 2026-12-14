import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Cpu,
  Flame,
  Gamepad2,
  HardDrive,
  History,
  Info,
  Layers,
  MemoryStick,
  Monitor,
  Moon,
  Play,
  RefreshCw,
  RotateCcw,
  Search,
  Shield,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Sun,
  Terminal,
  Trash2,
  Zap,
} from "lucide-react";
import { api, isTauriRuntime } from "./api";
import type {
  BackupEntry,
  CleanTarget,
  ConsoleLog,
  ProfileInfo,
  RamActionInfo,
  RamDetails,
  RiskLevel,
  SystemOverview,
  TweakCategory,
  TweakInfo,
  TweakStatus,
} from "./types";

type TabId = "dashboard" | "tweaks" | "ram" | "cleaner" | "backups" | "console";

const CATEGORY_LABELS: Record<TweakCategory | "all", string> = {
  all: "Todas",
  gaming: "Gaming",
  performance: "Rendimiento",
  network: "Red",
  privacy: "Privacidad",
  services: "Servicios",
  interface: "Interfaz",
  system: "Sistema",
};

const RISK_LABELS: Record<RiskLevel, string> = {
  safe: "Seguro",
  moderate: "Moderado",
  advanced: "Avanzado",
};

const STATUS_LABELS: Record<TweakStatus, string> = {
  applied: "Aplicado",
  not_applied: "No aplicado",
  partial: "Parcial",
  unsupported: "No soportado",
};

function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  let idx = 0;
  let val = bytes;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx++;
  }
  return `${val.toFixed(idx >= 2 ? 1 : 0)} ${units[idx]}`;
}

export default function App() {
  const [tab, setTab] = useState<TabId>("dashboard");
  const [theme, setTheme] = useState<"oled" | "light">(() => {
    if (typeof window !== "undefined") {
      const saved = window.localStorage.getItem("mkfz-theme");
      if (saved === "light" || saved === "oled") return saved;
    }
    return "oled";
  });
  const [dryRun, setDryRun] = useState<boolean>(false);
  const [busy, setBusy] = useState<boolean>(false);
  const [toast, setToast] = useState<string | null>(null);

  const [system, setSystem] = useState<SystemOverview | null>(null);
  const [tweaks, setTweaks] = useState<TweakInfo[]>([]);
  const [profiles, setProfiles] = useState<ProfileInfo[]>([]);
  const [backups, setBackups] = useState<BackupEntry[]>([]);
  const [backupPath, setBackupPath] = useState<string>("");
  const [cleanTargets, setCleanTargets] = useState<CleanTarget[]>([]);
  const [selectedClean, setSelectedClean] = useState<Set<string>>(new Set());

  const [ramDetails, setRamDetails] = useState<RamDetails | null>(null);
  const [ramActions, setRamActions] = useState<RamActionInfo[]>([]);
  const [autoPurgeEnabled, setAutoPurgeEnabled] = useState<boolean>(false);
  const [autoPurgeThresholdMb, setAutoPurgeThresholdMb] = useState<number>(2048);
  const [autoPurgeCount, setAutoPurgeCount] = useState<number>(0);
  const lastAutoPurgeRef = useRef<number>(0);

  const [search, setSearch] = useState<string>("");
  const [categoryFilter, setCategoryFilter] = useState<TweakCategory | "all">("all");
  const [riskFilter, setRiskFilter] = useState<RiskLevel | "all">("all");
  const [selectedTweaks, setSelectedTweaks] = useState<Set<string>>(new Set());
  const [expandedDetails, setExpandedDetails] = useState<Set<string>>(new Set());
  const [logs, setLogs] = useState<ConsoleLog[]>([]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3800);
  }, []);

  const pushLog = useCallback(
    (level: ConsoleLog["level"], title: string, lines: string[]) => {
      const now = new Date().toLocaleTimeString();
      setLogs((prev) => [
        {
          id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
          time: now,
          level,
          title,
          lines: lines.filter(Boolean),
        },
        ...prev,
      ]);
    },
    []
  );

  const refreshAll = useCallback(async () => {
    if (!isTauriRuntime()) {
      pushLog("warn", "Modo navegador detectado", [
        "Ejecuta 'npm run tauri dev' para conectar el motor Rust nativo.",
      ]);
      return;
    }
    try {
      const [sys, tw, prof, bks, bPath, ram, rActions] = await Promise.all([
        api.getSystemOverview(),
        api.listTweaks(),
        api.listProfiles(),
        api.listBackups(),
        api.getBackupPath(),
        api.getRamDetails(),
        api.listRamActions(),
      ]);
      setSystem(sys);
      setTweaks(tw);
      setProfiles(prof);
      setBackups(bks);
      setBackupPath(bPath);
      setRamDetails(ram);
      setRamActions(rActions);
    } catch (err) {
      pushLog("error", "Error cargando estado del sistema", [String(err)]);
    }
  }, [pushLog]);

  const scanCleanerTargets = useCallback(async () => {
    if (!isTauriRuntime()) return;
    setBusy(true);
    try {
      const items = await api.scanCleaner();
      setCleanTargets(items);
      setSelectedClean(new Set(items.filter((i) => i.safe).map((i) => i.id)));
      pushLog("info", "Escaneo de limpieza completado", [
        `${items.length} objetivos analizados.`,
      ]);
    } catch (err) {
      pushLog("error", "Error escaneando limpieza", [String(err)]);
    } finally {
      setBusy(false);
    }
  }, [pushLog]);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    window.localStorage.setItem("mkfz-theme", theme);
  }, [theme]);

  useEffect(() => {
    refreshAll();
    scanCleanerTargets();
  }, [refreshAll, scanCleanerTargets]);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    const timer = setInterval(async () => {
      try {
        const [sys, ram] = await Promise.all([
          api.getSystemOverview(),
          api.getRamDetails(),
        ]);
        setSystem(sys);
        setRamDetails(ram);

        if (autoPurgeEnabled && !dryRun) {
          const freeMb = ram.freeBytes / 1_048_576;
          const now = Date.now();
          if (freeMb < autoPurgeThresholdMb && now - lastAutoPurgeRef.current > 60_000) {
            lastAutoPurgeRef.current = now;
            const actionId =
              ram.osFamily === "linux" ? "linux_all_caches" : "win_standby_list";
            const res = await api.executeRamClean(actionId, false);
            setRamDetails(res.after);
            if (res.success) {
              setAutoPurgeCount((c) => c + 1);
              pushLog("success", "Auto-Limpieza RAM (Standby)", [
                `RAM libre bajó de ${autoPurgeThresholdMb} MB (${freeMb.toFixed(0)} MB). ${res.message}`,
                ...res.logs,
              ]);
            }
          }
        }
      } catch {
        // silent background refresh
      }
    }, 4000);
    return () => clearInterval(timer);
  }, [autoPurgeEnabled, autoPurgeThresholdMb, dryRun, pushLog]);

  const appliedCount = useMemo(
    () => tweaks.filter((t) => t.status === "applied").length,
    [tweaks]
  );

  const filteredTweaks = useMemo(() => {
    const q = search.trim().toLowerCase();
    return tweaks.filter((t) => {
      if (categoryFilter !== "all" && t.category !== categoryFilter) return false;
      if (riskFilter !== "all" && t.risk !== riskFilter) return false;
      if (
        q &&
        !t.name.toLowerCase().includes(q) &&
        !t.description.toLowerCase().includes(q) &&
        !t.id.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [tweaks, categoryFilter, riskFilter, search]);

  const handleToggleTweak = async (tweak: TweakInfo) => {
    if (!isTauriRuntime()) return;
    setBusy(true);
    const shouldRevert = tweak.status === "applied";
    try {
      const res = shouldRevert
        ? await api.revertTweak(tweak.id, dryRun)
        : await api.applyTweak(tweak.id, dryRun);
      pushLog(
        res.dryRun ? "dry" : res.success ? "success" : "error",
        `${shouldRevert ? "Revertir" : "Aplicar"}: ${tweak.name}`,
        [res.message, ...res.logs]
      );
      showToast(res.message);
      await refreshAll();
    } catch (err) {
      pushLog("error", `Error en ${tweak.name}`, [String(err)]);
      showToast("Error ejecutando optimización.");
    } finally {
      setBusy(false);
    }
  };

  const handleApplyBatch = async (ids: string[], label: string) => {
    if (!isTauriRuntime() || ids.length === 0) return;
    setBusy(true);
    try {
      const results = await api.applyBatchTweaks(ids, dryRun);
      const ok = results.filter((r) => r.success).length;
      const lines = results.flatMap((r) => [
        `${r.success ? "✔" : "✖"} [${r.tweakId}] ${r.message}`,
        ...r.logs.map((l) => `   ${l}`),
      ]);
      pushLog(
        dryRun ? "dry" : ok === results.length ? "success" : "warn",
        `${label} (${ok}/${results.length} OK)`,
        lines
      );
      showToast(
        dryRun
          ? `Simulación completada (${results.length} ajustes). Revisa Consola.`
          : `${label}: ${ok}/${results.length} aplicados.`
      );
      setSelectedTweaks(new Set());
      await refreshAll();
    } catch (err) {
      pushLog("error", `Error en ${label}`, [String(err)]);
    } finally {
      setBusy(false);
    }
  };

  const handleRevertAll = async () => {
    if (!isTauriRuntime()) return;
    setBusy(true);
    try {
      const results = await api.revertAllBackedUp(dryRun);
      if (results.length === 0) {
        showToast("No hay backups pendientes de restaurar.");
        return;
      }
      const ok = results.filter((r) => r.success).length;
      pushLog(
        dryRun ? "dry" : ok === results.length ? "success" : "warn",
        `Restaurar todos los backups (${ok}/${results.length})`,
        results.map((r) => `${r.success ? "✔" : "✖"} [${r.tweakId}] ${r.message}`)
      );
      showToast(`Restaurados ${ok}/${results.length} ajustes.`);
      await refreshAll();
    } catch (err) {
      pushLog("error", "Error restaurando backups", [String(err)]);
    } finally {
      setBusy(false);
    }
  };

  const handleSnapshot = async () => {
    if (!isTauriRuntime()) return;
    setBusy(true);
    try {
      const [msg, snapLogs] = await api.createSystemSnapshot(dryRun);
      pushLog(dryRun ? "dry" : "success", "Snapshot del Sistema", [msg, ...snapLogs]);
      showToast(msg);
    } catch (err) {
      pushLog("error", "Error creando Snapshot", [String(err)]);
      showToast("No se pudo crear el snapshot (revisa Consola).");
    } finally {
      setBusy(false);
    }
  };

  const handleRunCleaner = async () => {
    if (!isTauriRuntime() || selectedClean.size === 0) return;
    setBusy(true);
    try {
      const ids = Array.from(selectedClean);
      const results = await api.runCleaner(ids, dryRun);
      const totalFreed = results.reduce((acc, r) => acc + r.freedBytes, 0);
      const totalFiles = results.reduce((acc, r) => acc + r.filesRemoved, 0);
      pushLog(
        dryRun ? "dry" : "success",
        `Limpieza completada (${formatBytes(totalFreed)}, ${totalFiles} archivos)`,
        results.flatMap((r) => [`[${r.targetId}] ${r.message}`, ...r.logs])
      );
      showToast(
        dryRun
          ? `Simulación: se liberarían ${formatBytes(totalFreed)}.`
          : `Limpieza lista: ${formatBytes(totalFreed)} liberados.`
      );
      await scanCleanerTargets();
    } catch (err) {
      pushLog("error", "Error ejecutando limpieza", [String(err)]);
    } finally {
      setBusy(false);
    }
  };

  const handleRamClean = async (actionId: string, label: string) => {
    if (!isTauriRuntime()) return;
    setBusy(true);
    try {
      const res = await api.executeRamClean(actionId, dryRun);
      setRamDetails(res.after);
      pushLog(
        res.dryRun ? "dry" : res.success ? "success" : "error",
        `RAM: ${label}`,
        [res.message, ...res.logs]
      );
      showToast(res.message);
    } catch (err) {
      pushLog("error", `Error en limpieza RAM (${label})`, [String(err)]);
      showToast("Error ejecutando limpieza de RAM.");
    } finally {
      setBusy(false);
    }
  };

  const handleElevate = async () => {
    if (!isTauriRuntime()) return;
    try {
      const msg = await api.requestElevation();
      pushLog("info", "Elevación de privilegios", [msg]);
      showToast(msg);
    } catch (err) {
      pushLog("error", "Error solicitando privilegios", [String(err)]);
      showToast("No se pudo elevar automáticamente.");
    }
  };

  const toggleSelectTweak = (id: string) => {
    setSelectedTweaks((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleDetails = (id: string) => {
    setExpandedDetails((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const totalCleanableBytes = useMemo(
    () =>
      cleanTargets
        .filter((t) => selectedClean.has(t.id))
        .reduce((acc, t) => acc + t.sizeBytes, 0),
    [cleanTargets, selectedClean]
  );

  const tabMeta: Record<TabId, { title: string; subtitle: string }> = {
    dashboard: {
      title: "Panel de Control",
      subtitle: "Estado en vivo del equipo y perfiles de optimización de 1 clic",
    },
    tweaks: {
      title: "Optimizaciones del Sistema",
      subtitle: "Ajustes gaming, rendimiento, red, privacidad y servicios 100% reversibles",
    },
    ram: {
      title: "Limpiador de RAM (Estilo RAMMap)",
      subtitle:
        "Purga nativa de Standby List, Working Sets y Caché del sistema vía API del kernel (Windows NT / Linux procfs)",
    },
    cleaner: {
      title: "Limpieza Segura",
      subtitle: "Libera temporales, cachés de shaders y DNS sin borrar Prefetch ni archivos críticos",
    },
    backups: {
      title: "Backups y Restauración",
      subtitle: "Historial automático de valores originales antes de cada modificación",
    },
    console: {
      title: "Consola de Ejecución",
      subtitle: "Registro transparente de comandos, claves de registro y parámetros sysctl",
    },
  };

  return (
    <div className="app-shell">
      {/* Sidebar */}
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">
            <Zap size={20} strokeWidth={2.6} />
          </div>
          <div className="brand-text">
            <h1>MKFZ Optimizer</h1>
            <span>Rust + Tauri v1.3</span>
          </div>
        </div>

        <nav className="nav-list">
          <button
            className={`nav-item ${tab === "dashboard" ? "active" : ""}`}
            onClick={() => setTab("dashboard")}
          >
            <Activity size={17} />
            <span>Panel</span>
          </button>

          <button
            className={`nav-item ${tab === "tweaks" ? "active" : ""}`}
            onClick={() => setTab("tweaks")}
          >
            <Gamepad2 size={17} />
            <span>Optimizaciones</span>
            <span className="nav-badge">
              {appliedCount}/{tweaks.length}
            </span>
          </button>

          <button
            className={`nav-item ${tab === "ram" ? "active" : ""}`}
            onClick={() => setTab("ram")}
          >
            <MemoryStick size={17} />
            <span>Memoria RAM</span>
            {ramDetails && (
              <span className="nav-badge">{ramDetails.usagePercent.toFixed(0)}%</span>
            )}
          </button>

          <button
            className={`nav-item ${tab === "cleaner" ? "active" : ""}`}
            onClick={() => setTab("cleaner")}
          >
            <Trash2 size={17} />
            <span>Limpieza</span>
          </button>

          <button
            className={`nav-item ${tab === "backups" ? "active" : ""}`}
            onClick={() => setTab("backups")}
          >
            <History size={17} />
            <span>Backups</span>
            {backups.length > 0 && <span className="nav-badge">{backups.length}</span>}
          </button>

          <button
            className={`nav-item ${tab === "console" ? "active" : ""}`}
            onClick={() => setTab("console")}
          >
            <Terminal size={17} />
            <span>Consola</span>
            {logs.length > 0 && <span className="nav-badge">{logs.length}</span>}
          </button>
        </nav>

        <div className="sidebar-footer">
          <div className="os-pill">
            <Monitor size={15} style={{ color: "var(--accent)" }} />
            <div style={{ overflow: "hidden" }}>
              <div style={{ fontWeight: 700, color: "var(--text-primary)", fontSize: 12 }}>
                {system ? `${system.osName} ${system.osVersion}` : "Detectando SO..."}
              </div>
              <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                {system ? `${system.isLaptop ? "Laptop" : "Escritorio"} · Kernel ${system.kernelVersion}` : "..."}
              </div>
            </div>
          </div>
        </div>
      </aside>

      {/* Main content */}
      <main className="main-area">
        <header className="topbar">
          <div className="topbar-title">
            <h2>{tabMeta[tab].title}</h2>
            <p>{tabMeta[tab].subtitle}</p>
          </div>

          <div className="topbar-actions">
            <button
              className="dry-run-toggle"
              onClick={() => setTheme((t) => (t === "oled" ? "light" : "oled"))}
              title="Cambiar entre Negro OLED y Blanco Tenue"
            >
              {theme === "oled" ? <Sun size={15} /> : <Moon size={15} />}
              <span>{theme === "oled" ? "Claro tenue" : "Negro OLED"}</span>
            </button>

            <button
              className={`dry-run-toggle ${dryRun ? "active" : ""}`}
              onClick={() => setDryRun((v) => !v)}
              title="Cuando está activo, muestra en consola qué cambiaría sin modificar el sistema"
            >
              <Sparkles size={15} />
              <span>Simulación: {dryRun ? "ON" : "OFF"}</span>
            </button>

            {system?.isElevated ? (
              <div className="elev-pill ok">
                <ShieldCheck size={15} />
                <span>{system.osFamily === "linux" ? "Root activo" : "Administrador"}</span>
              </div>
            ) : (
              <button
                className="elev-pill warn"
                onClick={handleElevate}
                title="Algunos ajustes requieren permisos de Administrador / Root"
              >
                <ShieldAlert size={15} />
                <span>Elevar permisos</span>
              </button>
            )}

            <button
              className="btn btn-secondary btn-sm"
              onClick={refreshAll}
              disabled={busy}
              title="Actualizar estado real del sistema"
            >
              <RefreshCw size={14} />
            </button>
          </div>
        </header>

        {dryRun && (
          <div className="dry-banner">
            <Info size={15} />
            <span>
              <strong>Modo Simulación (Dry-Run) activado:</strong> ningún cambio se escribirá en el
              registro, sysctl ni disco. Podrás revisar exactamente qué haría cada acción en la
              pestaña Consola.
            </span>
          </div>
        )}

        <div className="content-scroll">
          {/* DASHBOARD TAB */}
          {tab === "dashboard" && (
            <>
              <div className="stats-grid">
                <div className="stat-card">
                  <div className="stat-header">
                    <span>CPU</span>
                    <Cpu size={16} style={{ color: "var(--accent)" }} />
                  </div>
                  <div className="stat-value">
                    {system ? `${system.cpuUsage.toFixed(1)}%` : "--"}
                  </div>
                  <div className="meter">
                    <div
                      className="meter-fill"
                      style={{ width: `${Math.min(100, system?.cpuUsage ?? 0)}%` }}
                    />
                  </div>
                  <div className="stat-sub" title={system?.cpuBrand}>
                    {system ? `${system.cpuCores} hilos · ${system.cpuBrand}` : "Leyendo CPU..."}
                  </div>
                </div>

                <div className="stat-card">
                  <div className="stat-header">
                    <span>Memoria RAM</span>
                    <MemoryStick size={16} style={{ color: "var(--cyan)" }} />
                  </div>
                  <div className="stat-value">
                    {system
                      ? `${system.ramUsedGb.toFixed(1)} / ${system.ramTotalGb.toFixed(1)} GB`
                      : "--"}
                  </div>
                  <div className="meter">
                    <div
                      className="meter-fill"
                      style={{ width: `${Math.min(100, system?.ramUsagePercent ?? 0)}%` }}
                    />
                  </div>
                  <div className="stat-sub">
                    {system ? `${system.ramUsagePercent.toFixed(0)}% en uso` : "..."}
                  </div>
                </div>

                <div className="stat-card">
                  <div className="stat-header">
                    <span>Disco Principal</span>
                    <HardDrive size={16} color="#a78bfa" />
                  </div>
                  <div className="stat-value">
                    {system
                      ? `${system.diskUsedGb.toFixed(0)} / ${system.diskTotalGb.toFixed(0)} GB`
                      : "--"}
                  </div>
                  <div className="meter">
                    <div
                      className="meter-fill"
                      style={{ width: `${Math.min(100, system?.diskUsagePercent ?? 0)}%` }}
                    />
                  </div>
                  <div className="stat-sub">
                    {system ? `${system.diskUsagePercent.toFixed(0)}% ocupado` : "..."}
                  </div>
                </div>

                <div className="stat-card">
                  <div className="stat-header">
                    <span>Optimizaciones</span>
                    <Flame size={16} style={{ color: "var(--amber)" }} />
                  </div>
                  <div className="stat-value">
                    {appliedCount} / {tweaks.length}
                  </div>
                  <div className="meter">
                    <div
                      className="meter-fill"
                      style={{
                        width: `${tweaks.length ? (appliedCount / tweaks.length) * 100 : 0}%`,
                      }}
                    />
                  </div>
                  <div className="stat-sub">
                    {backups.length} backup(s) guardados para reversión
                  </div>
                </div>
              </div>

              <div className="section-header">
                <h3>
                  <Layers size={16} style={{ color: "var(--accent)" }} /> Perfiles Rápidos (1 Clic)
                </h3>
              </div>

              <div className="profiles-grid">
                {profiles.map((prof) => (
                  <div key={prof.id} className="profile-card">
                    <div className="profile-top">
                      <h4>{prof.name}</h4>
                      <span className="badge badge-safe">{prof.badge}</span>
                    </div>
                    <p>{prof.description}</p>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "space-between",
                        marginTop: 6,
                      }}
                    >
                      <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                        {prof.tweakIds.length} ajustes incluidos
                      </span>
                      <button
                        className="btn btn-primary btn-sm"
                        disabled={busy}
                        onClick={() => handleApplyBatch(prof.tweakIds, `Perfil ${prof.name}`)}
                      >
                        <Play size={13} />
                        <span>{dryRun ? "Simular" : "Aplicar perfil"}</span>
                      </button>
                    </div>
                  </div>
                ))}
              </div>

              <div className="section-header">
                <h3>
                  <Shield size={16} style={{ color: "var(--cyan)" }} /> Seguridad y Mantenimiento Rápido
                </h3>
              </div>

              <div className="quick-strip">
                <div>
                  <div style={{ fontSize: 13.5, fontWeight: 700, marginBottom: 3 }}>
                    Respalda antes de experimentar
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                    {system?.osFamily === "linux"
                      ? "Copia tus archivos /etc/sysctl.d antes de aplicar cambios o revierte cualquier ajuste en un clic."
                      : "Crea un Punto de Restauración de Windows oficial antes de aplicar optimizaciones."}
                  </div>
                </div>
                <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                  <button className="btn btn-secondary" disabled={busy} onClick={handleSnapshot}>
                    <ShieldCheck size={15} />
                    <span>
                      {system?.osFamily === "linux"
                        ? "Crear Snapshot sysctl"
                        : "Crear Punto de Restauración"}
                    </span>
                  </button>
                  <button className="btn btn-secondary" onClick={() => setTab("ram")}>
                    <MemoryStick size={15} />
                    <span>Limpiar RAM (RAMMap)</span>
                  </button>
                  <button
                    className="btn btn-secondary"
                    onClick={() => setTab("cleaner")}
                  >
                    <Trash2 size={15} />
                    <span>Ir a Limpieza</span>
                  </button>
                  <button
                    className="btn btn-danger"
                    disabled={busy || backups.length === 0}
                    onClick={handleRevertAll}
                  >
                    <RotateCcw size={15} />
                    <span>Restaurar Todo ({backups.length})</span>
                  </button>
                </div>
              </div>
            </>
          )}

          {/* TWEAKS TAB */}
          {tab === "tweaks" && (
            <>
              <div className="filters-bar">
                <div className="search-box">
                  <Search size={15} className="search-icon" />
                  <input
                    placeholder="Buscar optimización (ej. GameDVR, HAGS, BBR, telemetría...)"
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                  />
                </div>

                <div className="pill-group">
                  {(Object.keys(CATEGORY_LABELS) as Array<TweakCategory | "all">).map((cat) => (
                    <button
                      key={cat}
                      className={`filter-pill ${categoryFilter === cat ? "active" : ""}`}
                      onClick={() => setCategoryFilter(cat)}
                    >
                      {CATEGORY_LABELS[cat]}
                    </button>
                  ))}
                </div>

                <div className="pill-group">
                  {(["all", "safe", "moderate", "advanced"] as const).map((r) => (
                    <button
                      key={r}
                      className={`filter-pill ${riskFilter === r ? "active" : ""}`}
                      onClick={() => setRiskFilter(r)}
                    >
                      {r === "all" ? "Todo riesgo" : RISK_LABELS[r]}
                    </button>
                  ))}
                </div>
              </div>

              <div className="tweaks-list">
                {filteredTweaks.map((tweak) => {
                  const isApplied = tweak.status === "applied";
                  const isExpanded = expandedDetails.has(tweak.id);
                  return (
                    <div key={tweak.id} className={`tweak-card ${isApplied ? "applied" : ""}`}>
                      <div className="tweak-row">
                        <div className="tweak-left">
                          <input
                            type="checkbox"
                            className="tweak-checkbox"
                            checked={selectedTweaks.has(tweak.id)}
                            onChange={() => toggleSelectTweak(tweak.id)}
                          />
                          <div>
                            <div className="tweak-title-line">
                              <h4>{tweak.name}</h4>
                              <span
                                className={`badge ${
                                  tweak.risk === "safe"
                                    ? "badge-safe"
                                    : tweak.risk === "moderate"
                                    ? "badge-moderate"
                                    : "badge-advanced"
                                }`}
                              >
                                {RISK_LABELS[tweak.risk]}
                              </span>
                              <span
                                className={`badge ${
                                  isApplied
                                    ? "badge-safe"
                                    : tweak.status === "partial"
                                    ? "badge-moderate"
                                    : "badge-muted"
                                }`}
                              >
                                {isApplied && <CheckCircle2 size={11} />}
                                {STATUS_LABELS[tweak.status]}
                              </span>
                            </div>

                            <p className="tweak-desc">{tweak.description}</p>

                            <div className="tweak-meta">
                              <span>Categoría: {CATEGORY_LABELS[tweak.category]}</span>
                              {tweak.requiresAdmin && <span>· Requiere Admin/Root</span>}
                              {tweak.requiresReboot && <span>· Efecto completo al reiniciar</span>}
                              {tweak.hasBackup && (
                                <span style={{ color: "var(--cyan)" }}>· Backup guardado</span>
                              )}
                            </div>
                          </div>
                        </div>

                        <div className="tweak-actions">
                          <button
                            className="btn btn-secondary btn-sm"
                            onClick={() => toggleDetails(tweak.id)}
                            title="Ver detalles técnicos exactos"
                          >
                            {isExpanded ? <ChevronUp size={14} /> : <ChevronDown size={14} />}
                          </button>

                          <button
                            className={`btn btn-sm ${isApplied ? "btn-danger" : "btn-primary"}`}
                            disabled={busy || tweak.status === "unsupported"}
                            onClick={() => handleToggleTweak(tweak)}
                          >
                            {isApplied ? (
                              <>
                                <RotateCcw size={13} />
                                <span>{dryRun ? "Simular revertir" : "Revertir"}</span>
                              </>
                            ) : (
                              <>
                                <Play size={13} />
                                <span>{dryRun ? "Simular" : "Aplicar"}</span>
                              </>
                            )}
                          </button>
                        </div>
                      </div>

                      {isExpanded && (
                        <div className="tweak-details">
                          {tweak.details.map((d, idx) => (
                            <div key={idx}>{d}</div>
                          ))}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>

              {selectedTweaks.size > 0 && (
                <div className="batch-bar">
                  <span style={{ fontSize: 13, fontWeight: 600 }}>
                    {selectedTweaks.size} optimización(es) seleccionada(s)
                  </span>
                  <div style={{ display: "flex", gap: 8 }}>
                    <button
                      className="btn btn-secondary btn-sm"
                      onClick={() => setSelectedTweaks(new Set())}
                    >
                      Limpiar selección
                    </button>
                    <button
                      className="btn btn-primary btn-sm"
                      disabled={busy}
                      onClick={() =>
                        handleApplyBatch(Array.from(selectedTweaks), "Lote personalizado")
                      }
                    >
                      <Play size={13} />
                      <span>
                        {dryRun ? "Simular seleccionados" : "Aplicar seleccionados"}
                      </span>
                    </button>
                  </div>
                </div>
              )}
            </>
          )}

          {/* RAM CLEANER (RAMMAP STYLE) TAB */}
          {tab === "ram" && (
            <>
              <div className="ram-hero">
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: 12,
                    flexWrap: "wrap",
                  }}
                >
                  <div>
                    <div style={{ fontSize: 15, fontWeight: 800 }}>
                      Estado de Memoria Física{" "}
                      {ramDetails ? `(${formatBytes(ramDetails.totalBytes)} totales)` : ""}
                    </div>
                    <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 2 }}>
                      {ramDetails?.osFamily === "linux"
                        ? "Limpia PageCache, Slab y compacta RAM de forma nativa en el kernel Linux."
                        : "Implementación nativa en Rust de las mismas llamadas del kernel (NtSetSystemInformation) que usa Sysinternals RAMMap."}
                    </div>
                  </div>
                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                    <button
                      className="btn btn-primary"
                      disabled={busy}
                      onClick={() =>
                        handleRamClean(
                          ramDetails?.osFamily === "linux"
                            ? "linux_all_caches"
                            : "win_standby_list",
                          "Vaciar Standby List / Caché (Seguro en Directo)"
                        )
                      }
                    >
                      <Zap size={14} />
                      <span>
                        {dryRun ? "Simular Standby" : "Limpiar Standby (Seguro Gaming/Live)"}
                      </span>
                    </button>
                    <button
                      className="btn btn-secondary"
                      disabled={busy}
                      title="Incluye Empty Working Sets — úsalo solo cuando NO estés jugando ni en directo"
                      onClick={() =>
                        handleRamClean("full_rammap", "Limpieza Profunda estilo RAMMap")
                      }
                    >
                      <MemoryStick size={14} />
                      <span>
                        {dryRun ? "Simular Profunda" : "Limpieza Profunda (Sin juegos abiertos)"}
                      </span>
                    </button>
                  </div>
                </div>

                {ramDetails && ramDetails.totalBytes > 0 && (
                  <>
                    <div className="ram-bar">
                      <div
                        className="ram-seg-active"
                        style={{
                          width: `${(ramDetails.activeUsedBytes / ramDetails.totalBytes) * 100}%`,
                        }}
                        title={`En uso activo: ${formatBytes(ramDetails.activeUsedBytes)}`}
                      />
                      <div
                        className="ram-seg-cache"
                        style={{
                          width: `${(ramDetails.cachedStandbyBytes / ramDetails.totalBytes) * 100}%`,
                        }}
                        title={`Standby / Caché: ${formatBytes(ramDetails.cachedStandbyBytes)}`}
                      />
                      <div
                        className="ram-seg-free"
                        style={{
                          width: `${(ramDetails.freeBytes / ramDetails.totalBytes) * 100}%`,
                        }}
                        title={`Libre real: ${formatBytes(ramDetails.freeBytes)}`}
                      />
                    </div>

                    <div className="ram-legend">
                      <span className="ram-legend-item">
                        <span className="dot dot-active" />
                        <strong>En uso activo:</strong> {formatBytes(ramDetails.activeUsedBytes)}
                      </span>
                      <span className="ram-legend-item">
                        <span className="dot dot-cache" />
                        <strong>
                          {ramDetails.osFamily === "linux"
                            ? "PageCache / Slab:"
                            : "Standby / Caché Sistema:"}
                        </strong>{" "}
                        {formatBytes(ramDetails.cachedStandbyBytes)}
                      </span>
                      <span className="ram-legend-item">
                        <span className="dot dot-free" />
                        <strong>Libre real:</strong> {formatBytes(ramDetails.freeBytes)}
                      </span>
                      <span className="ram-legend-item" style={{ marginLeft: "auto" }}>
                        <strong>Disponible total:</strong> {formatBytes(ramDetails.availableBytes)} ·{" "}
                        {ramDetails.processCount} procesos
                      </span>
                    </div>
                  </>
                )}
              </div>

              <div className="quick-strip" style={{ marginBottom: 16 }}>
                <div>
                  <div style={{ fontSize: 13.5, fontWeight: 700, display: "flex", alignItems: "center", gap: 8 }}>
                    <span>Auto-Limpieza Inteligente (estilo ISLC)</span>
                    <span className={`badge ${autoPurgeEnabled ? "badge-safe" : "badge-muted"}`}>
                      {autoPurgeEnabled ? "Activa" : "Inactiva"}
                    </span>
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 2 }}>
                    Mientras la app siga abierta, vacía automáticamente la Standby List / caché si la RAM libre baja del umbral (enfriamiento de 60s).
                    {autoPurgeCount > 0 && ` · Limpiezas automáticas en esta sesión: ${autoPurgeCount}`}
                  </div>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <select
                    className="select-input"
                    value={autoPurgeThresholdMb}
                    onChange={(e) => setAutoPurgeThresholdMb(Number(e.target.value))}
                  >
                    <option value={1024}>Si libre &lt; 1 GB</option>
                    <option value={2048}>Si libre &lt; 2 GB</option>
                    <option value={4096}>Si libre &lt; 4 GB</option>
                    <option value={6144}>Si libre &lt; 6 GB</option>
                  </select>
                  <button
                    className={`btn btn-sm ${autoPurgeEnabled ? "btn-danger" : "btn-primary"}`}
                    onClick={() => {
                      setAutoPurgeEnabled((v) => !v);
                      showToast(
                        !autoPurgeEnabled
                          ? `Auto-limpieza activada (umbral < ${autoPurgeThresholdMb} MB).`
                          : "Auto-limpieza desactivada."
                      );
                    }}
                  >
                    {autoPurgeEnabled ? "Desactivar" : "Activar Auto-Purge"}
                  </button>
                </div>
              </div>

              <div className="section-header">
                <h3>
                  <Layers size={16} style={{ color: "var(--accent)" }} /> Acciones Individuales (Menú Empty de RAMMap)
                </h3>
              </div>

              <div className="tweaks-list">
                {ramActions.map((act) => (
                  <div key={act.id} className="tweak-card">
                    <div className="tweak-row">
                      <div>
                        <div className="tweak-title-line">
                          <h4>{act.name}</h4>
                          {act.recommended && (
                            <span className="badge badge-safe">Recomendado Gaming</span>
                          )}
                          {act.requiresAdmin && (
                            <span className="badge badge-moderate">Admin / Root</span>
                          )}
                        </div>
                        <p className="tweak-desc">{act.description}</p>
                        <div className="tweak-meta">
                          <code>{act.technicalCmd}</code>
                        </div>
                      </div>
                      <button
                        className={`btn btn-sm ${act.recommended ? "btn-primary" : "btn-secondary"}`}
                        disabled={busy}
                        onClick={() => handleRamClean(act.id, act.name)}
                      >
                        <Play size={13} />
                        <span>{dryRun ? "Simular" : "Ejecutar"}</span>
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {/* CLEANER TAB */}
          {tab === "cleaner" && (
            <>
              <div className="quick-strip" style={{ marginBottom: 16 }}>
                <div>
                  <div style={{ fontSize: 14, fontWeight: 700 }}>
                    Espacio recuperable seleccionado:{" "}
                    <span style={{ color: "var(--accent)" }}>{formatBytes(totalCleanableBytes)}</span>
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 2 }}>
                    Nota técnica: <code>C:\Windows\Prefetch</code> se excluye a propósito porque
                    borrarlo ralentiza el arranque de programas.
                  </div>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    className="btn btn-secondary"
                    disabled={busy}
                    onClick={scanCleanerTargets}
                  >
                    <RefreshCw size={14} />
                    <span>Re-escanear</span>
                  </button>
                  <button
                    className="btn btn-primary"
                    disabled={busy || selectedClean.size === 0}
                    onClick={handleRunCleaner}
                  >
                    <Trash2 size={14} />
                    <span>{dryRun ? "Simular limpieza" : "Limpiar seleccionados"}</span>
                  </button>
                </div>
              </div>

              <div className="tweaks-list">
                {cleanTargets.map((item) => {
                  const checked = selectedClean.has(item.id);
                  return (
                    <div key={item.id} className="tweak-card">
                      <div className="tweak-row">
                        <div className="tweak-left">
                          <input
                            type="checkbox"
                            className="tweak-checkbox"
                            checked={checked}
                            onChange={() =>
                              setSelectedClean((prev) => {
                                const next = new Set(prev);
                                if (next.has(item.id)) next.delete(item.id);
                                else next.add(item.id);
                                return next;
                              })
                            }
                          />
                          <div>
                            <div className="tweak-title-line">
                              <h4>{item.name}</h4>
                              <span className="badge badge-safe">Seguro</span>
                              {item.requiresAdmin && (
                                <span className="badge badge-moderate">Admin/Root</span>
                              )}
                            </div>
                            <p className="tweak-desc">{item.description}</p>
                            <div className="tweak-meta">
                              <span>Ruta/Cmd: {item.pathHint}</span>
                              {item.fileCount > 0 && <span>· {item.fileCount} archivos</span>}
                            </div>
                          </div>
                        </div>

                        <div style={{ fontWeight: 800, fontSize: 15, color: "var(--accent)" }}>
                          {item.sizeBytes > 0 ? formatBytes(item.sizeBytes) : "Acción"}
                        </div>
                      </div>
                    </div>
                  );
                })}
              </div>
            </>
          )}

          {/* BACKUPS TAB */}
          {tab === "backups" && (
            <>
              <div className="quick-strip" style={{ marginBottom: 16 }}>
                <div>
                  <div style={{ fontSize: 13.5, fontWeight: 700 }}>
                    Archivo de respaldos JSON ({backups.length} guardados)
                  </div>
                  <div style={{ fontSize: 11.5, color: "var(--text-secondary)", marginTop: 2 }}>
                    {backupPath || "Se crea automáticamente al aplicar tu primera optimización."}
                  </div>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button className="btn btn-secondary" disabled={busy} onClick={handleSnapshot}>
                    <ShieldCheck size={14} />
                    <span>Crear Snapshot del SO</span>
                  </button>
                  <button
                    className="btn btn-danger"
                    disabled={busy || backups.length === 0}
                    onClick={handleRevertAll}
                  >
                    <RotateCcw size={14} />
                    <span>Restaurar Todo</span>
                  </button>
                </div>
              </div>

              {backups.length === 0 ? (
                <div className="empty-state">
                  <History size={28} style={{ marginBottom: 8, opacity: 0.6 }} />
                  <div>Todavía no hay backups registrados.</div>
                  <div style={{ fontSize: 12, marginTop: 4 }}>
                    Cada vez que apliques una optimización, su valor original se guardará aquí para
                    que puedas deshacerla exactamente como estaba.
                  </div>
                </div>
              ) : (
                <div className="tweaks-list">
                  {backups.map((b) => (
                    <div key={b.id} className="tweak-card">
                      <div className="tweak-row">
                        <div>
                          <div className="tweak-title-line">
                            <h4>{b.tweakName}</h4>
                            <span className="badge badge-cyan">{b.os}</span>
                          </div>
                          <div className="tweak-meta">
                            <span>ID: {b.tweakId}</span>
                            <span>· Guardado: {new Date(b.timestamp).toLocaleString()}</span>
                          </div>
                        </div>
                        <button
                          className="btn btn-danger btn-sm"
                          disabled={busy}
                          onClick={async () => {
                            setBusy(true);
                            try {
                              const res = await api.revertTweak(b.tweakId, dryRun);
                              pushLog(
                                res.dryRun ? "dry" : res.success ? "success" : "error",
                                `Restaurar backup: ${b.tweakName}`,
                                [res.message, ...res.logs]
                              );
                              showToast(res.message);
                              await refreshAll();
                            } finally {
                              setBusy(false);
                            }
                          }}
                        >
                          <RotateCcw size={13} />
                          <span>Restaurar original</span>
                        </button>
                      </div>
                      <div className="tweak-details">
                        {JSON.stringify(b.previousValues, null, 2)}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </>
          )}

          {/* CONSOLE TAB */}
          {tab === "console" && (
            <>
              <div className="section-header">
                <h3>
                  <Terminal size={16} style={{ color: "var(--accent)" }} /> Historial de operaciones ({logs.length})
                </h3>
                <button
                  className="btn btn-secondary btn-sm"
                  onClick={() => setLogs([])}
                  disabled={logs.length === 0}
                >
                  Limpiar consola
                </button>
              </div>

              <div className="console-box">
                {logs.length === 0 ? (
                  <div style={{ color: "var(--text-muted)" }}>
                    Aquí verás cada clave de registro, parámetro sysctl o comando ejecutado (tanto
                    en modo real como en Simulación).
                  </div>
                ) : (
                  logs.map((entry) => (
                    <div key={entry.id} className={`log-entry ${entry.level}`}>
                      <div className="log-head">
                        <span className="log-time">[{entry.time}]</span>
                        <span>{entry.title}</span>
                      </div>
                      {entry.lines.map((line, i) => (
                        <div key={i} className="log-line">
                          {line}
                        </div>
                      ))}
                    </div>
                  ))
                )}
              </div>
            </>
          )}
        </div>
      </main>

      {toast && (
        <div className="toast">
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <AlertTriangle size={15} style={{ color: "var(--accent)" }} />
            <span>{toast}</span>
          </div>
        </div>
      )}
    </div>
  );
}
