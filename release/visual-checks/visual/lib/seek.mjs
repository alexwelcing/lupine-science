// Serialized into the browser by both the publication gate and its regression.
export async function seekMediaFrame(media, timeSeconds) {
  if (!(media instanceof HTMLMediaElement)) throw new Error('video-frame selector must target an HTMLMediaElement');
  media.pause();
  if (media.readyState < HTMLMediaElement.HAVE_METADATA) {
    await new Promise((resolve, reject) => {
      media.addEventListener('loadedmetadata', resolve, { once: true });
      media.addEventListener('error', () => reject(new Error('media metadata failed to load')), { once: true });
    });
  }
  if (timeSeconds < 0 || timeSeconds > media.duration) throw new Error(`video frame time ${timeSeconds} is outside media duration ${media.duration}`);
  if (Math.abs(media.currentTime - timeSeconds) > 0.0001) {
    await new Promise((resolve, reject) => {
      media.addEventListener('seeked', resolve, { once: true });
      media.addEventListener('error', () => reject(new Error('media seek failed')), { once: true });
      media.currentTime = timeSeconds;
    });
  }
  if (Math.abs(media.currentTime - timeSeconds) > 0.0001) {
    throw new Error('video did not seek to requested time: ' + media.currentTime + ' vs ' + timeSeconds);
  }
}
