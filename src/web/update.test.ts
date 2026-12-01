import { describe, expect, it, vi } from "vitest";
import { checkRelease, isNewer, isReleaseLink, readRelease } from "./update";

const repository = "najm/studio";
const release = {
  tag_name: "v0.2.0",
  html_url: "https://github.com/najm/studio/releases/tag/v0.2.0",
  assets: [
    { name: "latest.json", browser_download_url: "https://github.com/najm/studio/releases/download/v0.2.0/latest.json" },
    { name: "NAJM Studio_0.2.0_x64-setup.exe", browser_download_url: "https://github.com/najm/studio/releases/download/v0.2.0/NAJM.Studio_0.2.0_x64-setup.exe" },
  ],
};

describe("release check", () => {
  it("compares plain versions only", () => {
    expect(isNewer("v0.2.0", "0.1.9")).toBe(true);
    expect(isNewer("0.10.0", "0.9.0")).toBe(true);
    expect(isNewer("0.1.0", "0.1.0")).toBe(false);
    expect(isNewer("0.0.9", "0.1.0")).toBe(false);
    expect(isNewer("v0.2.0-beta", "0.1.0")).toBe(false);
  });

  it("offers the installer of a newer release from the configured repository", () => {
    expect(readRelease(release, "0.1.0", repository)).toEqual({
      version: "0.2.0", page: release.html_url, download: release.assets[1].browser_download_url,
    });
    expect(readRelease(release, "0.2.0", repository)).toBeUndefined();
    expect(readRelease({ ...release, prerelease: true }, "0.1.0", repository)).toBeUndefined();
    expect(readRelease({ ...release, html_url: "https://example.com/x" }, "0.1.0", repository)).toBeUndefined();
  });

  it("prefers the x64 installer over ARM builds", () => {
    const base = "https://github.com/najm/studio/releases/download/v0.2.0/";
    const assets = [
      { name: "Studio-arm64-setup.exe", browser_download_url: `${base}Studio-arm64-setup.exe` },
      { name: "Studio_x64_en-US.msi", browser_download_url: `${base}Studio_x64_en-US.msi` },
      { name: "Studio_x64-setup.exe", browser_download_url: `${base}Studio_x64-setup.exe` },
    ];
    expect(readRelease({ ...release, assets }, "0.1.0", repository)?.download).toBe(`${base}Studio_x64-setup.exe`);
    expect(readRelease({ ...release, assets: assets.slice(0, 1) }, "0.1.0", repository)?.download).toBe(release.html_url);
  });

  it("falls back to the release page without a trusted installer", () => {
    const assets = [{ name: "setup.exe", browser_download_url: "https://evil.example/setup.exe" }];
    expect(readRelease({ ...release, assets }, "0.1.0", repository)?.download).toBe(release.html_url);
  });

  it("rejects links outside the repository releases", () => {
    expect(isReleaseLink("https://github.com/najm/studio/releases/latest", repository)).toBe(true);
    expect(isReleaseLink("https://github.com/najm/studio-fake/releases/x", repository)).toBe(false);
    expect(isReleaseLink("https://github.com/najm/studio/releases/x\" & calc", repository)).toBe(false);
    expect(isReleaseLink("https://github.com/najm/studio/releases/x", "")).toBe(false);
  });

  it("stays quiet when offline, unconfigured or unreachable", async () => {
    const request = vi.fn();
    await expect(checkRelease("0.1.0", request, "", () => true)).resolves.toEqual({ kind: "unavailable" });
    await expect(checkRelease("0.1.0", request, repository, () => false)).resolves.toEqual({ kind: "offline" });
    expect(request).not.toHaveBeenCalled();
    request.mockRejectedValueOnce(new TypeError("network"));
    await expect(checkRelease("0.1.0", request, repository, () => true)).resolves.toEqual({ kind: "unavailable" });
    request.mockResolvedValueOnce(new Response("", { status: 404 }));
    await expect(checkRelease("0.1.0", request, repository, () => true)).resolves.toEqual({ kind: "current" });
  });

  it("reports a newer release", async () => {
    const request = vi.fn().mockResolvedValue(new Response(JSON.stringify(release)));
    await expect(checkRelease("0.1.0", request, repository, () => true)).resolves.toMatchObject({ kind: "update", update: { version: "0.2.0" } });
    expect(request).toHaveBeenCalledWith("https://api.github.com/repos/najm/studio/releases/latest", expect.anything());
  });
});
