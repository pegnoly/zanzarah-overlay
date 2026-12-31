import { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useQuery } from "@tanstack/react-query";
import { NavLink, Outlet } from "react-router-dom";
import { api } from "@/api/commands";
import { WizformElementType } from "@/types/models";
import Localization, {LanguageType} from "@/locale.ts";

interface ElementOption {
  label: string;
  value: WizformElementType;
}

function formatElementLabel(name: string) {
  return name.replace(/([a-z])([A-Z0-9])/g, "$1 $2");
}

const NON_PRESENTED_ELEMENTS = [WizformElementType.NeutralOne, WizformElementType.Custom2, WizformElementType.Custom3, WizformElementType.Custom5];

const ELEMENT_OPTIONS: ElementOption[] = Object.keys(WizformElementType)
  .filter((key) => Number.isNaN(Number(key)))
  .map((key) => ({
    label: formatElementLabel(key),
    value: WizformElementType[
      key as keyof typeof WizformElementType
    ] as WizformElementType,
  }));

export function WizformsPanel() {
  const [selectedElement, setSelectedElement] = useState<WizformElementType>(
    WizformElementType.Nature,
  );


  const wizformsQuery = useQuery({
    queryKey: api.wizformsQueryKey(selectedElement),
    queryFn: () => api.loadWizforms(selectedElement),
  });

  const wizforms = wizformsQuery.data ?? [];

  return (
    <div className="flex h-full min-h-0 w-full overflow-hidden rounded-2xl border border-white/10 bg-[#120d18]/75 text-white shadow-[0_20px_60px_rgba(0,0,0,0.45)] backdrop-blur-2xl">
      <aside className="flex w-60 shrink-0 flex-col bg-linear-to-b from-[#241b32]/70 via-[#1a1325]/65 to-[#120d18]/60 px-4 py-5 shadow-[inset_-1px_0_0_rgba(255,255,255,0.06)]">
        <h2 className="mb-6 px-1 text-lg font-bold uppercase leading-tight tracking-wide text-white/90">
          Sidebar Menu
        </h2>
        <nav aria-label="Wizform elements" className="flex flex-col">
          {ELEMENT_OPTIONS.filter((e) => !NON_PRESENTED_ELEMENTS.includes(e.value)).map((option) => {
            const isSelected = option.value === selectedElement;
            return (
              <button
                aria-pressed={isSelected}
                className={`border-b border-white/10 px-4 py-3 text-left text-sm transition-colors ${
                  isSelected
                    ? "bg-linear-to-r from-white via-white to-white/65 font-medium text-[#1b1425] shadow-[0_0_18px_rgba(255,255,255,0.15)]"
                    : "text-white/70 hover:bg-white/5 hover:text-white"
                }`}
                key={option.value}
                onClick={() => setSelectedElement(option.value)}
                type="button"
              >
                {Localization.getWizformElementName(LanguageType.Ru, option.value)}
              </button>
            );
          })}
        </nav>
      </aside>

      <div className="flex min-w-0 flex-1 overflow-hidden">
        <section
          aria-label="Wizform list"
          className="flex min-w-0 flex-1 flex-col overflow-y-auto p-8"
        >
          <header className="mb-6 flex items-baseline justify-between gap-4 border-b border-white/10 pb-4">
            <h1 className="text-xl font-semibold tracking-tight">
              {Localization.getWizformElementName(LanguageType.Ru, selectedElement)}
            </h1>
            {!wizformsQuery.isPending && !wizformsQuery.error && (
              <span className="text-xs uppercase tracking-widest text-white/45">
                {wizforms.length} wizforms
              </span>
            )}
          </header>

          {wizformsQuery.isPending ? (
            <p className="text-sm text-white/60">Loading wizforms...</p>
          ) : wizformsQuery.error ? (
            <p className="text-sm text-red-300">
              Could not load wizforms: {wizformsQuery.error.message}
            </p>
          ) : wizforms.length === 0 ? (
            <p className="text-sm text-white/60">
              No wizforms found for this element.
            </p>
          ) : (
            <div className="grid w-full grid-cols-[repeat(auto-fill,minmax(4.5rem,1fr))] gap-3">
              {wizforms.map((wizform) => (
                <NavLink
                  className={({ isActive }) =>
                    `group flex min-w-0 flex-col items-center gap-1.5 rounded-md border p-2 transition-colors ${
                      isActive
                        ? "border-white/35 bg-white/[0.09]"
                        : "border-white/10 bg-white/3 hover:border-white/25 hover:bg-white/[0.07]"
                    }`
                  }
                  key={wizform.id}
                  to={`/main/wizforms/${wizform.number}`}
                >
                  <div className="flex aspect-square w-full items-center justify-center">
                    <img
                      alt={wizform.name}
                      className="max-h-full max-w-full object-contain [image-rendering:pixelated]"
                      loading="lazy"
                      src={convertFileSrc(wizform.icon_path)}
                    />
                  </div>
                  <span
                    className="w-full truncate text-center text-xs text-white/75 group-hover:text-white"
                    title={wizform.name}
                  >
                    {wizform.name}
                  </span>
                </NavLink>
              ))}
            </div>
          )}
        </section>

        <section
          aria-label="Wizform details"
          className="flex min-w-0 flex-1 flex-col overflow-y-auto border-l border-white/10 p-8"
        >
          <Outlet />
        </section>
      </div>
    </div>
  );
}

export default WizformsPanel;
