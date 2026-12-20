/** What check_update reports (src-tauri/src/updater.rs). */
export interface UpdateInfo {
  current: string;
  latest: string | null;
  available: boolean;
  kind: string;
  can_install: boolean;
  page: string;
  notes: string | null;
  /** This copy's build number (0 for local builds). */
  build: number;
  /** The latest release's build number (0 if unknown). */
  latest_build: number;
  /** A republished patch of the version this copy has. */
  patch: boolean;
}

/** "0.1.4" or "0.1.4 (build 57)". */
export const versionLabel = (version: string | null, build: number) => (build ? `${version} (build ${build})` : `${version}`);

/** Key for "Later": a version, or a version + build for patches. */
export const skipKey = (info: UpdateInfo) => `${info.latest}+${info.latest_build}`;
