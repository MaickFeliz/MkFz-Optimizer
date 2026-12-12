import { invoke } from "@tauri-apps/api/core";
import type {
  BackupEntry,
  CleanResult,
  CleanTarget,
  ExecutionResult,
  ProfileInfo,
  RamActionInfo,
  RamCleanResult,
  RamDetails,
  SystemOverview,
  TweakInfo,
} from "./types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const api = {
  getSystemOverview: () => invoke<SystemOverview>("get_system_overview"),
  listTweaks: () => invoke<TweakInfo[]>("list_tweaks"),
  listProfiles: () => invoke<ProfileInfo[]>("list_profiles"),
  applyTweak: (tweakId: string, dryRun: boolean) =>
    invoke<ExecutionResult>("apply_tweak", { tweakId, dryRun }),
  revertTweak: (tweakId: string, dryRun: boolean) =>
    invoke<ExecutionResult>("revert_tweak", { tweakId, dryRun }),
  applyBatchTweaks: (tweakIds: string[], dryRun: boolean) =>
    invoke<ExecutionResult[]>("apply_batch_tweaks", { tweakIds, dryRun }),
  revertAllBackedUp: (dryRun: boolean) =>
    invoke<ExecutionResult[]>("revert_all_backed_up", { dryRun }),
  listBackups: () => invoke<BackupEntry[]>("list_backups"),
  getBackupPath: () => invoke<string>("get_backup_path"),
  createSystemSnapshot: (dryRun: boolean) =>
    invoke<[string, string[]]>("create_system_snapshot", { dryRun }),
  scanCleaner: () => invoke<CleanTarget[]>("scan_cleaner"),
  runCleaner: (targetIds: string[], dryRun: boolean) =>
    invoke<CleanResult[]>("run_cleaner", { targetIds, dryRun }),
  requestElevation: () => invoke<string>("request_elevation"),
  getRamDetails: () => invoke<RamDetails>("get_ram_details"),
  listRamActions: () => invoke<RamActionInfo[]>("list_ram_actions"),
  executeRamClean: (actionId: string, dryRun: boolean) =>
    invoke<RamCleanResult>("execute_ram_clean", { actionId, dryRun }),
};
