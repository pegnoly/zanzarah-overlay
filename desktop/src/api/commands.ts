import { invoke } from "@tauri-apps/api/core";
import type {
  LocationModel,
  LocationWizformEntry,
  WizformElementType,
  WizformLocationEntry,
  WizformModel,
  WizformPreviewModel,
} from "@/types/models";

/**
 * Static API library wrapping Tauri commands.
 *
 * Usage:
 * ```tsx
 * useQuery({
 *   queryKey: api.wizformsQueryKey(WizformElementType.Nature),
 *   queryFn: () => api.loadWizforms(WizformElementType.Nature),
 * });
 * ```
 */
export const api = {
  /** Calls the `load_wizforms` Tauri command. */
  async loadWizforms(element: WizformElementType): Promise<WizformPreviewModel[]> {
    try {
      return await invoke<WizformPreviewModel[]>("load_wizforms", { element });
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Calls the `load_wizform` Tauri command. */
  async loadWizform(number: number): Promise<WizformModel | null> {
    try {
      return await invoke<WizformModel | null>("load_wizform", { number });
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Calls the `load_wizform_locations` Tauri command. */
  async loadWizformLocations(number: number): Promise<WizformLocationEntry[]> {
    try {
      return await invoke<WizformLocationEntry[]>("load_wizform_locations", {
        number,
      });
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Calls the `load_section_locations` Tauri command. */
  async loadSectionLocations(sectionId: number): Promise<LocationModel[]> {
    try {
      return await invoke<LocationModel[]>("load_section_locations", {
        sectionId,
      });
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Calls the `load_location_wizforms` Tauri command. */
  async loadLocationWizforms(locationId: number): Promise<LocationWizformEntry[]> {
    try {
      return await invoke<LocationWizformEntry[]>("load_location_wizforms", {
        locationId,
      });
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Calls the `get_wizform_icons_dir` Tauri command. */
  async getWizformIconsDir(): Promise<string> {
    try {
      return await invoke<string>("get_wizform_icons_dir");
    } catch (error) {
      throw error instanceof Error ? error : new Error(String(error));
    }
  },

  /** Builds the TanStack Query key for `load_wizforms`. */
  wizformsQueryKey(element: WizformElementType) {
    return ["wizforms", element] as const;
  },

  /** Builds the TanStack Query key for `load_wizform`. */
  wizformQueryKey(number: number) {
    return ["wizform", number] as const;
  },

  /** Builds the TanStack Query key for `load_wizform_locations`. */
  wizformLocationsQueryKey(number: number) {
    return ["wizform", number, "locations"] as const;
  },

  /** Builds the TanStack Query key for `load_section_locations`. */
  sectionLocationsQueryKey(sectionId: number) {
    return ["section", sectionId, "locations"] as const;
  },

  /** Builds the TanStack Query key for `load_location_wizforms`. */
  locationWizformsQueryKey(locationId: number) {
    return ["location", locationId, "wizforms"] as const;
  },

  /** Builds the TanStack Query key for `get_wizform_icons_dir`. */
  wizformIconsDirQueryKey() {
    return ["wizforms", "icons-dir"] as const;
  },
} as const;
