export type TweakCategory =
  | "gaming"
  | "performance"
  | "network"
  | "privacy"
  | "services"
  | "interface"
  | "system";

export type RiskLevel = "safe" | "moderate" | "advanced";

export type TweakStatus = "applied" | "not_applied" | "partial" | "unsupported";

export interface TweakInfo {
  id: string;
  name: string;
  description: string;
  category: TweakCategory;
  risk: RiskLevel;
  requiresAdmin: boolean;
  requiresReboot: boolean;
  status: TweakStatus;
  details: string[];
  os: string;
  hasBackup: boolean;
}

export interface SystemOverview {
  osFamily: string;
  osName: string;
  osVersion: string;
  kernelVersion: string;
  hostname: string;
  cpuBrand: string;
  cpuCores: number;
  cpuUsage: number;
  ramTotalGb: number;
  ramUsedGb: number;
  ramUsagePercent: number;
  diskTotalGb: number;
  diskUsedGb: number;
  diskUsagePercent: number;
  uptimeHours: number;
  isElevated: boolean;
}

export interface ExecutionResult {
  tweakId: string;
  action: string;
  success: boolean;
  dryRun: boolean;
  message: string;
  logs: string[];
  newStatus: TweakStatus;
}

export interface BackupEntry {
  id: string;
  tweakId: string;
  tweakName: string;
  timestamp: string;
  os: string;
  previousValues: Record<string, unknown>;
}

export interface ProfileInfo {
  id: string;
  name: string;
  description: string;
  badge: string;
  tweakIds: string[];
}

export interface CleanTarget {
  id: string;
  name: string;
  description: string;
  pathHint: string;
  sizeBytes: number;
  fileCount: number;
  requiresAdmin: boolean;
  safe: boolean;
}

export interface CleanResult {
  targetId: string;
  success: boolean;
  dryRun: boolean;
  freedBytes: number;
  filesRemoved: number;
  message: string;
  logs: string[];
}

export interface ConsoleLog {
  id: string;
  time: string;
  level: "info" | "success" | "warn" | "error" | "dry";
  title: string;
  lines: string[];
}
