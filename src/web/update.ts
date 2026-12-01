// Release check: asks GitHub for the latest Studio release and offers its installer.
// Public repository of Studio. Until it exists GitHub answers 404 and the check stays quiet.
export const releaseRepository = "7ehsaCodes/najm-studio";

export interface Update { version: string; page: string; download: string }

interface Release {
  tag_name?: unknown; html_url?: unknown; draft?: unknown; prerelease?: unknown;
  assets?: { name?: unknown; browser_download_url?: unknown }[];
}

/** Numeric parts of "v1.2.3", or undefined when the tag is not a plain version. */
function parts(version: string) {
  const match = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(version.trim());
  return match ? match.slice(1).map(Number) : undefined;
}

export function isNewer(candidate: string, current: string) {
  const next = parts(candidate);
  const now = parts(current);
  if (!next || !now) return false;
  for (let index = 0; index < 3; index++) {
    if (next[index] !== now[index]) return next[index] > now[index];
  }
  return false;
}

/** Only links inside the configured repository's releases are opened. */
export function isReleaseLink(url: string, repository = releaseRepository) {
  return Boolean(repository) && url.startsWith(`https://github.com/${repository}/releases/`) && !/[\s"'<>^`|]/.test(url);
}

export function readRelease(release: Release, current: string, repository = releaseRepository): Update | undefined {
  if (release.draft || release.prerelease || typeof release.tag_name !== "string" || typeof release.html_url !== "string") return undefined;
  if (!isNewer(release.tag_name, current) || !isReleaseLink(release.html_url, repository)) return undefined;
  // Windows x64 installer first: NSIS setup, then MSI, then any other .exe. ARM builds are skipped.
  const score = (name: string) => (/arm64|aarch64/i.test(name) ? -99 : 0)
    + (/setup\.exe$/i.test(name) ? 3 : /\.msi$/i.test(name) ? 2 : /\.exe$/i.test(name) ? 1 : -9)
    + (/x64|amd64|x86_64/i.test(name) ? 4 : 0);
  const installer = (release.assets ?? [])
    .filter((asset) => typeof asset.name === "string" && score(asset.name) > 0
      && typeof asset.browser_download_url === "string" && isReleaseLink(asset.browser_download_url, repository))
    .sort((left, right) => score(right.name as string) - score(left.name as string))[0];
  return {
    version: release.tag_name.replace(/^v/, ""),
    page: release.html_url,
    download: (installer?.browser_download_url as string | undefined) ?? release.html_url,
  };
}

export type ReleaseCheck = { kind: "update"; update: Update } | { kind: "current" } | { kind: "offline" } | { kind: "unavailable" };

/** One short request; any network or GitHub problem is reported, never thrown. */
export async function checkRelease(current: string, request: typeof fetch = fetch,
  repository = releaseRepository, online = () => navigator.onLine): Promise<ReleaseCheck> {
  if (!repository) return { kind: "unavailable" };
  if (!online()) return { kind: "offline" };
  try {
    const response = await request(`https://api.github.com/repos/${repository}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
      signal: AbortSignal.timeout(5000),
      cache: "no-store",
    });
    if (response.status === 404) return { kind: "current" };
    if (!response.ok) return { kind: "unavailable" };
    const update = readRelease(await response.json() as Release, current, repository);
    return update ? { kind: "update", update } : { kind: "current" };
  } catch {
    return online() ? { kind: "unavailable" } : { kind: "offline" };
  }
}
