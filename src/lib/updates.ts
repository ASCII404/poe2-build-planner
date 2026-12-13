/** What check_update reports (src-tauri/src/updater.rs). */
export interface UpdateInfo {
  current: string;
  latest: string | null;
  available: boolean;
  kind: string;
  can_install: boolean;
  page: string;
  notes: string | null;
}
