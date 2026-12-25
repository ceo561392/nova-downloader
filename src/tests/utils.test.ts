import { describe, expect, it } from "vitest";
import {
  formatBytes,
  formatDuration,
  formatEta,
  formatSpeed,
  isValidMediaUrl,
  isValidTimestamp,
} from "@/lib/utils";

describe("Nova Downloader Frontend Utilities", () => {
  it("validates public http/https URLs and blocks unsafe schemes/local hosts", () => {
    expect(isValidMediaUrl("https://example.com/video/123")).toBe(true);
    expect(isValidMediaUrl("http://media.site.org/clip")).toBe(true);
    expect(isValidMediaUrl("javascript:alert(1)")).toBe(false);
    expect(isValidMediaUrl("file:///C:/Windows/win.ini")).toBe(false);
    expect(isValidMediaUrl("http://localhost:3000/test")).toBe(false);
    expect(isValidMediaUrl("http://127.0.0.1/test")).toBe(false);
    expect(isValidMediaUrl("")).toBe(false);
  });

  it("formats bytes, speeds, durations, and ETAs accurately", () => {
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1024 * 1024 * 25)).toBe("25.0 MB");
    expect(formatBytes(0)).toBe("—");

    expect(formatSpeed(2 * 1024 * 1024)).toBe("2.0 MB/s");
    expect(formatDuration(95)).toBe("1:35");
    expect(formatDuration(3665)).toBe("1:01:05");
    expect(formatEta(45)).toBe("45s");
    expect(formatEta(130)).toBe("2m 10s");
  });

  it("validates FFmpeg HH:MM:SS timestamps", () => {
    expect(isValidTimestamp("00:00:15")).toBe(true);
    expect(isValidTimestamp("01:23:45.250")).toBe(true);
    expect(isValidTimestamp("99:99")).toBe(false);
    expect(isValidTimestamp("00:00:10; calc")).toBe(false);
  });
});
