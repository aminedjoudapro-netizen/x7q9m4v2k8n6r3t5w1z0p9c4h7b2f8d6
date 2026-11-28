const MAX_PHOTO_BYTES = 8 * 1024 * 1024;
const MAX_PIXELS = 24_000_000;
const AVATAR_SIZE = 128;
const imageTypes = new Set(["image/png", "image/jpeg", "image/webp"]);
const jpegFrames = new Set([0xc0, 0xc1, 0xc2, 0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf]);

export const acceptedPhotoTypes = [...imageTypes].join(",");

export function canShowPhoto(value) {
  return typeof value === "string" &&
    value.length <= 350_000 && /^data:image\/png;base64,[A-Za-z0-9+/]+={0,2}$/.test(value);
}

function jpegDimensions(data) {
  const view = new DataView(data.buffer);
  let cursor = 2;
  while (cursor + 4 < data.length && data[cursor] === 0xff) {
    while (data[cursor] === 0xff) cursor += 1;
    const marker = data[cursor++];
    if (marker === 0xda || marker === 0xd9 || cursor + 2 > data.length) break;
    const size = view.getUint16(cursor);
    if (size < 2 || cursor + size > data.length) break;
    if (jpegFrames.has(marker) && size >= 7) {
      return [view.getUint16(cursor + 5), view.getUint16(cursor + 3)];
    }
    cursor += size;
  }
  return null;
}

function dimensions(data, type) {
  const view = new DataView(data.buffer);
  const matches = (at, ...bytes) => bytes.every((byte, index) => data[at + index] === byte);
  if (type === "image/png" && data.length >= 24 &&
      matches(0, 137, 80, 78, 71, 13, 10, 26, 10) && matches(12, 73, 72, 68, 82)) {
    return [view.getUint32(16), view.getUint32(20)];
  }
  if (type === "image/jpeg" && matches(0, 255, 216, 255)) return jpegDimensions(data);
  if (type === "image/webp" && data.length >= 30 &&
      matches(0, 82, 73, 70, 70) && matches(8, 87, 69, 66, 80)) {
    if (matches(12, 86, 80, 56, 88)) {
      const read24 = offset => data[offset] + data[offset + 1] * 256 + data[offset + 2] * 65_536;
      return [read24(24) + 1, read24(27) + 1];
    }
    if (matches(12, 86, 80, 56, 76) && data[20] === 47) {
      const packed = view.getUint32(21, true);
      return [(packed & 0x3fff) + 1, ((packed >> 14) & 0x3fff) + 1];
    }
    if (matches(12, 86, 80, 56, 32) && matches(23, 157, 1, 42)) {
      return [view.getUint16(26, true) & 0x3fff, view.getUint16(28, true) & 0x3fff];
    }
  }
  return null;
}

export async function avatarPhoto(file) {
  if (!file || !imageTypes.has(file.type) || file.size === 0 || file.size > MAX_PHOTO_BYTES) {
    throw new Error("invalidPhoto");
  }
  // Check the actual header and its declared dimensions before asking WebView2 to decode pixels.
  const size = dimensions(new Uint8Array(await file.arrayBuffer()), file.type);
  if (!size || size.some(dimension => dimension < 1)) throw new Error("invalidPhoto");
  if (size[0] * size[1] > MAX_PIXELS) throw new Error("photoTooLarge");

  const bitmap = await createImageBitmap(file);
  try {
    if (bitmap.width * bitmap.height > MAX_PIXELS) throw new Error("photoTooLarge");
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = AVATAR_SIZE;
    const context = canvas.getContext("2d");
    const side = Math.min(bitmap.width, bitmap.height);
    context.drawImage(bitmap, (bitmap.width - side) / 2, (bitmap.height - side) / 2,
      side, side, 0, 0, AVATAR_SIZE, AVATAR_SIZE);
    const output = canvas.toDataURL("image/png");
    if (!canShowPhoto(output)) throw new Error("invalidPhoto");
    return output;
  } finally {
    bitmap.close();
  }
}
