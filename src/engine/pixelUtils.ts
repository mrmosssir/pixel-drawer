import type { RGBA, SelectionRect } from '../types';

export function hexToRgba(hex: string, alpha = 255): RGBA {
  const clean = hex.replace('#', '');
  const r = parseInt(clean.slice(0, 2), 16) || 0;
  const g = parseInt(clean.slice(2, 4), 16) || 0;
  const b = parseInt(clean.slice(4, 6), 16) || 0;
  return [r, g, b, alpha];
}

export function rgbaToHex(r: number, g: number, b: number): string {
  const toHex = (n: number) => n.toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
}

export function bytesToBase64(bytes: Uint8ClampedArray): string {
  const chunkSize = 0x8000;
  let binary = '';
  for (let i = 0; i < bytes.length; i += chunkSize) {
    const chunk = bytes.subarray(i, Math.min(i + chunkSize, bytes.length));
    binary += String.fromCharCode.apply(null, chunk as unknown as number[]);
  }
  return btoa(binary);
}

export function base64ToBytes(b64: string): Uint8ClampedArray {
  const binary = atob(b64);
  const bytes = new Uint8ClampedArray(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

export interface Point {
  x: number;
  y: number;
}

export function getLinePixels(x0: number, y0: number, x1: number, y1: number): Point[] {
  const pixels: Point[] = [];
  const dx = Math.abs(x1 - x0);
  const dy = Math.abs(y1 - y0);
  const sx = x0 < x1 ? 1 : -1;
  const sy = y0 < y1 ? 1 : -1;
  let err = dx - dy;

  let cx = x0;
  let cy = y0;
  while (true) {
    pixels.push({ x: cx, y: cy });
    if (cx === x1 && cy === y1) break;
    const e2 = 2 * err;
    if (e2 > -dy) {
      err -= dy;
      cx += sx;
    }
    if (e2 < dx) {
      err += dx;
      cy += sy;
    }
  }
  return pixels;
}

export function getRectPixels(x0: number, y0: number, x1: number, y1: number): Point[] {
  const pixels: Point[] = [];
  const minX = Math.min(x0, x1);
  const maxX = Math.max(x0, x1);
  const minY = Math.min(y0, y1);
  const maxY = Math.max(y0, y1);

  for (let x = minX; x <= maxX; x++) {
    pixels.push({ x, y: minY });
    if (maxY !== minY) pixels.push({ x, y: maxY });
  }
  for (let y = minY + 1; y < maxY; y++) {
    pixels.push({ x: minX, y });
    if (maxX !== minX) pixels.push({ x: maxX, y });
  }
  return pixels;
}

export function getEllipsePixels(x0: number, y0: number, x1: number, y1: number): Point[] {
  const pixels: Point[] = [];
  const minX = Math.min(x0, x1);
  const maxX = Math.max(x0, x1);
  const minY = Math.min(y0, y1);
  const maxY = Math.max(y0, y1);

  const width = maxX - minX;
  const height = maxY - minY;
  if (width === 0 && height === 0) return [{ x: minX, y: minY }];

  let a = width;
  const b = height;
  let b1 = b & 1;
  let dx = 4 * (1 - a) * b * b;
  let dy = 4 * (b1 + 1) * a * a;
  let err = dx + dy + b1 * a * a;

  let xStart = minX;
  let xEnd = maxX;
  let yStart = minY + Math.floor((b + 1) / 2);
  let yEnd = yStart - b1;
  a *= 8 * a;
  b1 = 8 * b * b;

  do {
    pixels.push(
      { x: xEnd, y: yStart },
      { x: xStart, y: yStart },
      { x: xStart, y: yEnd },
      { x: xEnd, y: yEnd },
    );
    const e2 = 2 * err;
    if (e2 <= dy) {
      yStart++;
      yEnd--;
      err += dy += a;
    }
    if (e2 >= dx || 2 * err > dy) {
      xStart++;
      xEnd--;
      err += dx += b1;
    }
  } while (xStart <= xEnd);

  return pixels;
}

/** True polygon fill (scanline even-odd rule) for Lasso selection */
export function fillPolygonMask(points: Point[], width: number, height: number): Uint8Array {
  const mask = new Uint8Array(width * height);
  if (points.length === 0) return mask;
  if (points.length < 3) {
    for (const p of points) {
      if (p.x >= 0 && p.x < width && p.y >= 0 && p.y < height) {
        mask[p.y * width + p.x] = 1;
      }
    }
    return mask;
  }

  // Also mark boundary pixels along polygon edges
  for (let i = 0; i < points.length; i++) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    for (const pt of getLinePixels(a.x, a.y, b.x, b.y)) {
      if (pt.x >= 0 && pt.x < width && pt.y >= 0 && pt.y < height) {
        mask[pt.y * width + pt.x] = 1;
      }
    }
  }

  let minY = height;
  let maxY = 0;
  for (const p of points) {
    if (p.y < minY) minY = p.y;
    if (p.y > maxY) maxY = p.y;
  }
  minY = Math.max(0, minY);
  maxY = Math.min(height - 1, maxY);

  const n = points.length;
  for (let y = minY; y <= maxY; y++) {
    const scanY = y + 0.5;
    const intersections: number[] = [];
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const yi = points[i].y + 0.5;
      const yj = points[j].y + 0.5;
      if ((yi > scanY) !== (yj > scanY)) {
        const xi = points[i].x + 0.5;
        const xj = points[j].x + 0.5;
        const intersectX = xi + ((scanY - yi) * (xj - xi)) / (yj - yi);
        intersections.push(intersectX);
      }
    }
    intersections.sort((a, b) => a - b);
    for (let k = 0; k + 1 < intersections.length; k += 2) {
      const xStart = Math.max(0, Math.floor(intersections[k]));
      const xEnd = Math.min(width - 1, Math.floor(intersections[k + 1]));
      for (let x = xStart; x <= xEnd; x++) {
        mask[y * width + x] = 1;
      }
    }
  }

  return mask;
}

export function computeMaskBounds(
  mask: Uint8Array,
  width: number,
  height: number,
): SelectionRect | null {
  let minX = width;
  let maxX = -1;
  let minY = height;
  let maxY = -1;

  for (let y = 0; y < height; y++) {
    const rowOffset = y * width;
    for (let x = 0; x < width; x++) {
      if (mask[rowOffset + x]) {
        if (x < minX) minX = x;
        if (x > maxX) maxX = x;
        if (y < minY) minY = y;
        if (y > maxY) maxY = y;
      }
    }
  }

  if (maxX < minX || maxY < minY) return null;
  return {
    x: minX,
    y: minY,
    width: maxX - minX + 1,
    height: maxY - minY + 1,
  };
}
