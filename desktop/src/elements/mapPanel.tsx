import {
  useLayoutEffect,
  useRef,
  useState,
  type MouseEvent,
  type PointerEvent,
} from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useQuery } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";
import mapImage from "@/assets/map/map.svg";
import marker1 from "@/assets/map/1.png";
import marker2 from "@/assets/map/2.png";
import marker3 from "@/assets/map/3.png";
import marker4 from "@/assets/map/4.png";
import marker5 from "@/assets/map/5.png";
import marker6 from "@/assets/map/6.png";
import marker7 from "@/assets/map/7.png";
import marker8 from "@/assets/map/8.png";
import marker9 from "@/assets/map/9.png";
import marker10 from "@/assets/map/10.png";
import { api } from "@/api/commands";
import Localization, { LanguageType } from "@/locale.ts";
import { WizformElementType, type LocationModel, type LocationWizformEntry } from "@/types/models";

interface Marker {
  id: number;
  src: string;
  title: string;
  x: number;
  y: number;
}

interface MarkerPosition {
  x: number;
  y: number;
}

interface DragState {
  pointerId: number;
  markerId: number;
  offsetX: number;
  offsetY: number;
}

const MARKER_SOURCES = [
  marker1,
  marker2,
  marker3,
  marker4,
  marker5,
  marker6,
  marker7,
  marker8,
  marker9,
  marker10,
];

const MAP_ASPECT_RATIO = 640 / 480;
const MARKER_WIDTH_PERCENT = 10.5;
const MARKER_RADIUS_X = MARKER_WIDTH_PERCENT / 2;
const MARKER_RADIUS_Y = MARKER_RADIUS_X * MAP_ASPECT_RATIO;
const POPUP_GAP_PERCENT = 1.5;
const STORAGE_KEY = "zanzarah-overlay.map-marker-positions";

/**
 * Frontend-only setting: enable to drag markers and reposition them on the map.
 * Saved positions are used regardless of this flag.
 */
const ENABLE_MARKER_DRAG = false;

/** Saved map-relative percentage positions for sections 1–10. */
const SAVED_MARKER_POSITIONS: Record<number, MarkerPosition> = {
  1: { x: 54.12784325118344, y: 69.2188194409637 },
  2: { x: 75.40557430743246, y: 49.00930613336007 },
  3: { x: 17.761437288556678, y: 84.51532762315286 },
  4: { x: 13.182507361694121, y: 55.74581056922794 },
  5: { x: 74.06641187895495, y: 21.405003798434645 },
  6: { x: 12.927758029246665, y: 20.080460690380256 },
  7: { x: 86.49008745605097, y: 76.4307945003199 },
  8: { x: 32.77753377114124, y: 46.42282513964302 },
  9: { x: 42.79017605413194, y: 82.57492988319997 },
  10: { x: 33.51880042905904, y: 19.168575594118366 },
};

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, value));
}

function getSectionTitle(sectionId: number) {
  return Localization.getLocationSectionName(LanguageType.Ru, sectionId) ?? `Раздел ${sectionId}`;
}

function clampMarkerPosition(position: MarkerPosition): MarkerPosition {
  return {
    x: clamp(position.x, MARKER_RADIUS_X, 100 - MARKER_RADIUS_X),
    y: clamp(position.y, MARKER_RADIUS_Y, 100 - MARKER_RADIUS_Y),
  };
}

function loadStoredPositions(): Map<number, MarkerPosition> {
  const positions = new Map<number, MarkerPosition>();
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) {
      return positions;
    }
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") {
      return positions;
    }
    for (const [key, value] of Object.entries(parsed)) {
      const id = Number(key);
      if (!Number.isInteger(id) || id <= 0 || !value || typeof value !== "object") {
        continue;
      }
      const { x, y } = value as Partial<MarkerPosition>;
      if (typeof x === "number" && Number.isFinite(x) && typeof y === "number" && Number.isFinite(y)) {
        positions.set(id, clampMarkerPosition({ x, y }));
      }
    }
  } catch {
    // Ignore unavailable or corrupted storage and fall back to saved defaults.
  }
  return positions;
}

function savePositions(markers: Marker[]) {
  const payload: Record<number, MarkerPosition> = {};
  for (const marker of markers) {
    payload[marker.id] = { x: marker.x, y: marker.y };
  }
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Storage may be unavailable; positions still remain for this session.
  }
}

/** Builds markers from saved map-relative positions, with stored drag edits taking precedence. */
function createMarkers(): Marker[] {
  const storedPositions = loadStoredPositions();

  return MARKER_SOURCES.map((src, index) => {
    const id = index + 1;
    const saved = SAVED_MARKER_POSITIONS[id] ?? { x: 50, y: 50 };
    const position = storedPositions.get(id) ?? clampMarkerPosition(saved);
    return {
      id,
      src,
      title: getSectionTitle(id),
      ...position,
    };
  });
}

interface LocationPopupProps {
  location: LocationModel;
  marker: Marker;
}

function groupWizformsByElement(wizforms: LocationWizformEntry[]) {
  const groups = new Map<WizformElementType, LocationWizformEntry[]>();
  for (const wizform of wizforms) {
    const group = groups.get(wizform.element) ?? [];
    group.push(wizform);
    groups.set(wizform.element, group);
  }
  return Array.from(groups.entries()).sort(([first], [second]) => first - second);
}

function LocationPopup({ location, marker }: LocationPopupProps) {
  const wizformsQuery = useQuery({
    queryKey: api.locationWizformsQueryKey(location.id),
    queryFn: () => api.loadLocationWizforms(location.id),
  });

  const opensToRight = marker.x < 50;
  const popupRef = useRef<HTMLElement>(null);
  const [position, setPosition] = useState<{ left: number; top: number } | null>(null);

  useLayoutEffect(() => {
    const popup = popupRef.current;
    const parent = popup?.parentElement;
    if (!popup || !parent) {
      return;
    }

    const updatePosition = () => {
      const currentPopup = popupRef.current;
      const currentParent = currentPopup?.parentElement;
      if (!currentPopup || !currentParent) {
        return;
      }
      const parentRect = currentParent.getBoundingClientRect();
      const popupWidth = currentPopup.offsetWidth;
      const popupHeight = currentPopup.offsetHeight;
      const viewportWidth = window.innerWidth;
      const viewportHeight = window.innerHeight;
      const margin = 8;
      const gap = 8;

      const preferredLeft = opensToRight
        ? parentRect.right + gap
        : parentRect.left - gap - popupWidth;
      const oppositeLeft = opensToRight
        ? parentRect.left - gap - popupWidth
        : parentRect.right + gap;
      const fits = (left: number) =>
        left >= margin && left + popupWidth <= viewportWidth - margin;

      let targetLeft: number;
      if (fits(preferredLeft)) {
        targetLeft = preferredLeft;
      } else if (fits(oppositeLeft)) {
        targetLeft = oppositeLeft;
      } else {
        const spaceRight = viewportWidth - margin - (parentRect.right + gap);
        const spaceLeft = parentRect.left - gap - margin;
        const spacePreferred = opensToRight ? spaceRight : spaceLeft;
        const spaceOpposite = opensToRight ? spaceLeft : spaceRight;
        targetLeft =
          spacePreferred >= spaceOpposite ? preferredLeft : oppositeLeft;
        targetLeft = Math.min(
          Math.max(targetLeft, margin),
          viewportWidth - margin - popupWidth,
        );
      }

      let targetTop = parentRect.top;
      if (targetTop + popupHeight > viewportHeight - margin) {
        targetTop = viewportHeight - margin - popupHeight;
      }
      targetTop = Math.max(targetTop, margin);

      const nextPosition = {
        left: targetLeft - parentRect.left,
        top: targetTop - parentRect.top,
      };
      setPosition((previous) =>
        previous &&
        Math.abs(previous.left - nextPosition.left) < 0.5 &&
        Math.abs(previous.top - nextPosition.top) < 0.5
          ? previous
          : nextPosition,
      );
    };

    updatePosition();
    const observer = new ResizeObserver(updatePosition);
    observer.observe(popup);
    observer.observe(parent);
    window.addEventListener("resize", updatePosition);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", updatePosition);
    };
  }, [location.id, opensToRight, wizformsQuery.data]);

  return (
    <aside
      aria-label={location.name}
      className={`absolute z-40 w-[46cqw] rounded-xl border border-white/25 bg-[#1a1423] p-[0.9cqw] text-white shadow-[0_12px_40px_rgba(0,0,0,0.65)] ${
        position
          ? ""
          : `top-0 ${opensToRight ? "left-full ml-[0.8cqw]" : "right-full mr-[0.8cqw]"}`
      }`}
      data-map-popup
      ref={popupRef}
      style={position ? { left: position.left, top: position.top } : undefined}
    >
      <header className="mb-[0.5cqw] flex items-start justify-between gap-[0.7cqw] border-b border-white/10 pb-[0.4cqw]">
        <h3 className="text-[1.4cqw] leading-tight font-semibold tracking-wider">
          {location.name}
        </h3>
        <Link
          aria-label="Закрыть"
          className="shrink-0 rounded px-[0.4cqw] text-[1.6cqw] leading-none text-white/60 transition-colors hover:bg-white/10 hover:text-white"
          to={`/main/map/section/${marker.id}`}
        >
          ×
        </Link>
      </header>
      {wizformsQuery.isPending ? (
        <p className="text-[1.15cqw] text-white/60">Загрузка визформ...</p>
      ) : wizformsQuery.error ? (
        <p className="text-[1.15cqw] text-red-300">
          Не удалось загрузить визформ: {wizformsQuery.error.message}
        </p>
      ) : wizformsQuery.data.length === 0 ? (
        <p className="text-[1.15cqw] text-white/60">Визформ нет.</p>
      ) : (
        <div className="flex flex-col gap-[0.45cqw]">
          {groupWizformsByElement(wizformsQuery.data).map(([element, wizforms]) => (
            <section key={element}>
              <h4 className="mb-[0.22cqw] border-l-2 border-white/40 pl-[0.4cqw] text-[0.95cqw] leading-tight font-semibold tracking-wider text-white/80 uppercase">
                {Localization.getWizformElementName(LanguageType.Ru, element) ??
                  `Элемент ${element}`}
              </h4>
              <div className="grid grid-cols-[repeat(auto-fill,minmax(3.2cqw,1fr))] gap-x-[0.35cqw] gap-y-[0.25cqw]">
                {wizforms.map((wizform) => (
                  <Link
                    className="flex min-w-0 flex-col items-center gap-[0.12cqw] rounded p-[0.1cqw] transition-colors hover:bg-white/10 hover:text-white"
                    key={wizform.number}
                    title={wizform.name}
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
                    <span className="w-full truncate text-center text-[0.85cqw] leading-tight text-white/75">
                      {wizform.name}
                    </span>
                  </Link>
                ))}
              </div>
            </section>
          ))}
        </div>
      )}
    </aside>
  );
}

interface SectionPopupProps {
  marker: Marker;
  selectedLocationId: number | null;
}

function SectionPopup({ marker, selectedLocationId }: SectionPopupProps) {
  const locationsQuery = useQuery({
    queryKey: api.sectionLocationsQueryKey(marker.id),
    queryFn: () => api.loadSectionLocations(marker.id),
  });

  const opensToRight = marker.x < 50;
  const horizontalStyle = opensToRight
    ? { left: `calc(${marker.x}% + ${MARKER_RADIUS_X + POPUP_GAP_PERCENT}%)` }
    : { right: `calc(${100 - marker.x}% + ${MARKER_RADIUS_X + POPUP_GAP_PERCENT}%)` };
  const selectedLocation =
    selectedLocationId !== null
      ? locationsQuery.data?.find((location) => location.id === selectedLocationId)
      : undefined;

  return (
    <aside
      aria-label={marker.title}
      className="absolute z-30 w-[26cqw] -translate-y-1/2"
      data-map-popup
      style={{ ...horizontalStyle, top: `clamp(28%, ${marker.y}%, 72%)` }}
    >
      <div className="max-h-[56cqh] overflow-y-auto rounded-xl border border-white/25 bg-[#1a1423] p-[1.2cqw] text-white shadow-[0_12px_40px_rgba(0,0,0,0.65)]">
        <header className="mb-[0.8cqw] flex items-start justify-between gap-[0.8cqw] border-b border-white/10 pb-[0.6cqw]">
          <h2 className="text-[1.5cqw] leading-tight font-semibold tracking-wider uppercase">
            {marker.title}
          </h2>
          <Link
            aria-label="Закрыть"
            className="shrink-0 rounded px-[0.4cqw] text-[1.7cqw] leading-none text-white/60 transition-colors hover:bg-white/10 hover:text-white"
            to="/main/map"
          >
            ×
          </Link>
        </header>
        {locationsQuery.isPending ? (
          <p className="text-[1.2cqw] text-white/60">Загрузка локаций...</p>
        ) : locationsQuery.error ? (
          <p className="text-[1.2cqw] text-red-300">
            Не удалось загрузить локации: {locationsQuery.error.message}
          </p>
        ) : locationsQuery.data.length === 0 ? (
          <p className="text-[1.2cqw] text-white/60">Локаций нет.</p>
        ) : (
          <ul className="flex flex-col gap-[0.15cqw] text-[1.25cqw]">
            {locationsQuery.data.map((location) => (
              <li key={location.id}>
                <Link
                  className={`-mx-[0.35cqw] block rounded px-[0.35cqw] py-[0.2cqw] transition-colors hover:bg-white/10 hover:text-white ${
                    selectedLocationId === location.id
                      ? "bg-white/15 text-white"
                      : "text-white/85"
                  }`}
                  to={`/main/map/section/${marker.id}/location/${location.id}`}
                >
                  {location.name}
                </Link>
              </li>
            ))}
          </ul>
        )}
      </div>
      {selectedLocation && (
        <LocationPopup location={selectedLocation} marker={marker} />
      )}
    </aside>
  );
}

export function MapPanel() {
  const {
    sectionId: sectionIdParam,
    locationId: locationIdParam,
  } = useParams<{ sectionId?: string; locationId?: string }>();
  const parsedSectionId = sectionIdParam !== undefined ? Number(sectionIdParam) : null;
  const activeSectionId =
    parsedSectionId !== null && Number.isInteger(parsedSectionId) && parsedSectionId > 0
      ? parsedSectionId
      : null;
  const parsedLocationId = locationIdParam !== undefined ? Number(locationIdParam) : null;
  const activeLocationId =
    parsedLocationId !== null && Number.isInteger(parsedLocationId) && parsedLocationId > 0
      ? parsedLocationId
      : null;
  const [markers, setMarkers] = useState<Marker[]>(createMarkers);
  const [draggingId, setDraggingId] = useState<number | null>(null);
  const mapRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<DragState | null>(null);
  const markersRef = useRef(markers);
  const activeMarker =
    activeSectionId !== null ? markers.find((marker) => marker.id === activeSectionId) : undefined;
  const visibleMarkers = activeSectionId !== null ? (activeMarker ? [activeMarker] : []) : markers;
  const dragEnabled = ENABLE_MARKER_DRAG && activeSectionId === null;
  const navigate = useNavigate();

  function handleMapBackgroundClick(event: MouseEvent<HTMLDivElement>) {
    if (activeSectionId === null) {
      return;
    }
    const target = event.target as Element | null;
    if (target?.closest("[data-map-popup]")) {
      return;
    }
    navigate("/main/map");
  }

  function updateMarkers(next: Marker[]) {
    markersRef.current = next;
    setMarkers(next);
  }

  function pointerPercent(event: PointerEvent) {
    const rect = mapRef.current?.getBoundingClientRect();
    if (!rect || rect.width === 0 || rect.height === 0) {
      return null;
    }
    return {
      x: ((event.clientX - rect.left) / rect.width) * 100,
      y: ((event.clientY - rect.top) / rect.height) * 100,
    };
  }

  function handlePointerDown(event: PointerEvent<HTMLAnchorElement>, marker: Marker) {
    if (!dragEnabled) {
      return;
    }
    if (event.button !== 0 && event.pointerType === "mouse") {
      return;
    }
    const pointer = pointerPercent(event);
    if (!pointer) {
      return;
    }
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    dragRef.current = {
      pointerId: event.pointerId,
      markerId: marker.id,
      offsetX: pointer.x - marker.x,
      offsetY: pointer.y - marker.y,
    };
    setDraggingId(marker.id);
  }

  function handlePointerMove(event: PointerEvent<HTMLAnchorElement>) {
    const drag = dragRef.current;
    if (!drag || drag.pointerId !== event.pointerId) {
      return;
    }
    const pointer = pointerPercent(event);
    if (!pointer) {
      return;
    }
    const position = clampMarkerPosition({
      x: pointer.x - drag.offsetX,
      y: pointer.y - drag.offsetY,
    });
    updateMarkers(
      markersRef.current.map((marker) =>
        marker.id === drag.markerId ? { ...marker, ...position } : marker,
      ),
    );
  }

  function finishDrag(event: PointerEvent<HTMLAnchorElement>) {
    const drag = dragRef.current;
    if (!drag || drag.pointerId !== event.pointerId) {
      return;
    }
    dragRef.current = null;
    setDraggingId(null);
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    savePositions(markersRef.current);
  }

  return (
    <div
      className="flex h-full min-h-0 w-full items-center justify-center rounded-2xl border border-white/10 bg-[#120d18]/75 p-4 text-white shadow-[0_20px_60px_rgba(0,0,0,0.45)] backdrop-blur-2xl"
      onClick={handleMapBackgroundClick}
    >
      <div className="flex h-full w-full items-center justify-center [container-type:size]">
        <div
          className="relative aspect-[4/3] rounded-xl [container-type:size]"
          ref={mapRef}
          style={{ width: "min(100cqw, calc(100cqh * 4 / 3))" }}
        >
          <img
            alt="Zanzarah world map"
            className="absolute inset-0 h-full w-full rounded-xl select-none object-contain"
            draggable={false}
            src={mapImage}
          />
          {visibleMarkers.map((marker) => (
            <Link
              aria-label={marker.title}
              className={`absolute block aspect-square w-[10.5%] -translate-x-1/2 -translate-y-1/2 overflow-hidden rounded-full border-2 bg-[#120d18] shadow-[0_4px_16px_rgba(0,0,0,0.55)] select-none ${
                dragEnabled
                  ? `touch-none ${
                      draggingId === marker.id
                        ? "z-10 cursor-grabbing border-white"
                        : "cursor-grab border-white/60"
                    }`
                  : "border-white/60 hover:border-white"
              }`}
              draggable={false}
              key={marker.id}
              onPointerCancel={dragEnabled ? finishDrag : undefined}
              onPointerDown={
                dragEnabled ? (event) => handlePointerDown(event, marker) : undefined
              }
              onPointerMove={dragEnabled ? handlePointerMove : undefined}
              onPointerUp={dragEnabled ? finishDrag : undefined}
              style={{ left: `${marker.x}%`, top: `${marker.y}%` }}
              to={`/main/map/section/${marker.id}`}
            >
              <img
                alt={marker.title}
                className="pointer-events-none h-full w-full select-none object-cover"
                draggable={false}
                src={marker.src}
              />
            </Link>
          ))}
          {visibleMarkers.map((marker) => (
            <div
              className="pointer-events-none absolute z-20 aspect-square w-[10.5%] -translate-x-1/2 -translate-y-1/2"
              key={marker.id}
              style={{ left: `${marker.x}%`, top: `${marker.y}%` }}
            >
              <div className="absolute top-0 left-1/2 -translate-x-1/2 -translate-y-1/2 whitespace-nowrap rounded-md border border-white/20 bg-[#120d18]/90 px-[0.6cqw] py-[0.2cqw] text-[1.3cqw] leading-tight font-medium text-white shadow-[0_2px_8px_rgba(0,0,0,0.5)] backdrop-blur-sm">
                {marker.title}
              </div>
            </div>
          ))}
          {activeSectionId !== null && activeMarker && (
            <SectionPopup marker={activeMarker} selectedLocationId={activeLocationId} />
          )}
        </div>
      </div>
    </div>
  );
}

export default MapPanel;
