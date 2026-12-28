// Used by the static Copper illustration and by the interactive scene.
// Radii, lighting, projection and camera are display choices. The only data
// are a Figure 4b signed error and its forecast, both in J/m².
export const radius = 460;
export const homeTilt = 18;
export const scale = 0.60;
export const coreScale = 0.35;

// An orthographic view of the circle where a horizontal plane cuts a
// sphere. The sign is preserved by the height of the centre for |tilt| < 90°.
export function section(value, degrees) {
  const h = value / scale;
  if (!(Math.abs(h) <= 1 && Math.abs(degrees) < 90)) throw RangeError('Outside comparison scale');
  const angle = degrees * Math.PI / 180;
  const rx = radius * Math.sqrt(1 - h*h);
  return { rx, ry:rx * Math.abs(Math.sin(angle)), cy:-radius * h * Math.cos(angle) };
}

export function coreRadius(error, forecast) {
  const ratio = Math.abs(error - forecast) / coreScale;
  if (!(ratio <= 1)) throw RangeError('Outside core scale');
  return radius * Math.sqrt(ratio);
}

export const signed = n => (n < 0 ? '−' : '+') + Math.abs(n).toFixed(5);
