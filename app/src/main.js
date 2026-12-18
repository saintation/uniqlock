const widgetContainer = document.getElementById('widget-container');
const bgVideo = document.getElementById('bg-video');
const bgAudio1 = document.getElementById('bg-audio');
const bgAudio2 = new Audio();
let activeAudio = bgAudio1;
const viewContainer = document.getElementById('viewContainer');
const time1El = document.querySelector('#time1 .time');
const time2El = document.querySelector('#time2 .time');
const missingWarning = document.getElementById('missing-warning');

let isIdle = false;
let isPlayingVideo = false;
let hasStartedVideo = false;
let lastTriggeredSlot = -1;
let lastPlayedVideo = "";
let lastPlayedAudio = "";
let clockTickCount = 0;
let lastTickSecond = -1;
let lastAudioMinute = -1;
let targetVolume = 1.0;
let clockTimerId = null;
let hasLoadedMedia = false;

const fadeTimers = new WeakMap();

const { convertFileSrc, invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const colorPalette = [
  "#ED1D24", "#FFA801", "#F1BB3F", "#4FB335", "#3386C8",
  "#4499BE", "#A6A6FE", "#6BD7D7", "#FF8CC7", "#88BF01",
  "#B3D6FE", "#EFD000", "#FBBC4A", "#F2914A", "#01B1ED"
];

let mediaAssets = {
  day_videos: [],
  day_audio: [],
  night_videos: [],
  night_audio: [],
  hour_videos: []
};

async function checkAndLoadMedia() {
  try {
    mediaAssets = await invoke("get_media_list");
    hasLoadedMedia = true;
    const hasVideos =
      mediaAssets.day_videos.length > 0 ||
      mediaAssets.night_videos.length > 0 ||
      mediaAssets.hour_videos.length > 0;
    if (!hasVideos) {
      missingWarning.classList.remove('hidden');
    } else {
      missingWarning.classList.add('hidden');
    }
  } catch (error) {
    console.error("Failed to load media list:", error);
  }
}

function getTimeOfDay(hour) {
  if (hour >= 6 && hour < 21) {
    return 'day';
  }
  return 'night';
}

function getRandomItem(arr, ignoreItem) {
  if (!arr || arr.length === 0) return null;
  if (arr.length === 1) return arr[0];
  const candidates = ignoreItem ? arr.filter((item) => item !== ignoreItem) : arr;
  const pool = candidates.length > 0 ? candidates : arr;
  return pool[Math.floor(Math.random() * pool.length)];
}

function cancelFade(audioObj) {
  if (!audioObj) return;
  const timerId = fadeTimers.get(audioObj);
  if (timerId !== undefined) {
    clearInterval(timerId);
    fadeTimers.delete(audioObj);
  }
}

function stopAudio(audioObj) {
  if (!audioObj) return;
  cancelFade(audioObj);
  audioObj.pause();
  audioObj.removeAttribute('src');
  audioObj.load();
}

function fadeOutAudio(audioObj) {
  if (!audioObj) return;
  cancelFade(audioObj);

  if (audioObj.paused || audioObj.muted) {
    stopAudio(audioObj);
    return;
  }

  const initialVol = audioObj.volume;
  if (initialVol <= 0) {
    stopAudio(audioObj);
    return;
  }

  const fadeSteps = 20;
  const fadeDuration = 1000;
  const stepTime = fadeDuration / fadeSteps;
  const volumeStep = initialVol / fadeSteps;
  let currentVolume = initialVol;

  const fadeOutInterval = setInterval(() => {
    currentVolume -= volumeStep;
    if (currentVolume <= 0) {
      audioObj.volume = 0;
      stopAudio(audioObj);
    } else {
      audioObj.volume = currentVolume;
    }
  }, stepTime);

  fadeTimers.set(audioObj, fadeOutInterval);
}

function applyVolume(vol) {
  targetVolume = Number.isFinite(vol) ? Math.min(1, Math.max(0, vol)) : 1.0;
  const isMuted = targetVolume === 0;
  bgAudio1.muted = isMuted;
  bgAudio2.muted = isMuted;

  if (!isMuted && !activeAudio.paused) {
    activeAudio.volume = targetVolume;
  }
}

function playAudio(targetAudio) {
  cancelFade(targetAudio);
  targetAudio.muted = targetVolume === 0;
  targetAudio.volume = targetVolume;
  targetAudio.play().catch((e) => console.error("Audio play error:", e));
}

function triggerVideo(timeOfDay) {
  let vids = timeOfDay === 'day' ? mediaAssets.day_videos : mediaAssets.night_videos;
  if (timeOfDay === 'hour') {
    vids = mediaAssets.hour_videos;
    if (!vids || vids.length === 0) {
      vids = getTimeOfDay(new Date().getHours()) === 'day'
        ? mediaAssets.day_videos
        : mediaAssets.night_videos;
    }
  }
  if (!vids || vids.length === 0) return;

  const randomVideo = getRandomItem(vids, lastPlayedVideo);
  if (!randomVideo) return;
  lastPlayedVideo = randomVideo;

  bgVideo.src = convertFileSrc(randomVideo);
  bgVideo.classList.remove('hidden');
  isPlayingVideo = true;
  hasStartedVideo = true;

  bgVideo.play().catch((e) => {
    console.error("Video play error:", e);
    isPlayingVideo = false;
    bgVideo.classList.add('hidden');
  });
}

function hideVideo(releaseSource = false) {
  bgVideo.classList.add('hidden');
  isPlayingVideo = false;
  bgVideo.pause();
  if (releaseSource) {
    bgVideo.removeAttribute('src');
    bgVideo.load();
  }
}

bgVideo.addEventListener('ended', () => {
  hideVideo(false);
});

function ensureAudioPlaying(timeOfDay, s, m) {
  if (!hasStartedVideo || !isIdle) return;

  let forceNew = false;
  if (s === 0 && lastAudioMinute !== m) {
    lastAudioMinute = m;
    forceNew = true;
  }

  if (forceNew || activeAudio.paused) {
    const auds = timeOfDay === 'day' ? mediaAssets.day_audio : mediaAssets.night_audio;
    if (!auds || auds.length === 0) return;
    const randomAudio = getRandomItem(auds, lastPlayedAudio);
    if (!randomAudio) return;
    lastPlayedAudio = randomAudio;

    if (forceNew && !activeAudio.paused) {
      fadeOutAudio(activeAudio);
      activeAudio = activeAudio === bgAudio1 ? bgAudio2 : bgAudio1;
    }

    cancelFade(activeAudio);
    activeAudio.src = convertFileSrc(randomAudio);
    playAudio(activeAudio);
  }
}

function onAudioEnded(event) {
  if (isIdle && event.target === activeAudio) {
    const now = new Date();
    ensureAudioPlaying(getTimeOfDay(now.getHours()), now.getSeconds(), now.getMinutes());
  }
}

bgAudio1.addEventListener('ended', onAudioEnded);
bgAudio2.addEventListener('ended', onAudioEnded);

let currentState = { bg: '#FFFFFF', text: '#ED1D24' };
let oldState = { bg: '#FFFFFF', text: '#ED1D24' };

// Initialize styles
time1El.parentElement.style.backgroundColor = currentState.bg;
time1El.parentElement.style.color = currentState.text;
time2El.parentElement.style.backgroundColor = currentState.bg;
time2El.parentElement.style.color = currentState.text;

function toggleColors(wipeDirection) {
  const t1 = time1El.parentElement;
  const t2 = time2El.parentElement;

  // Decide next state
  if (currentState.bg === '#FFFFFF') {
    oldState = { ...currentState };
    currentState = { bg: currentState.text, text: '#FFFFFF' };
  } else {
    oldState = { ...currentState };
    currentState = { bg: '#FFFFFF', text: getRandomItem(colorPalette, oldState.bg) };
  }

  // Apply depending on wipe direction
  if (wipeDirection === 'out') {
    // t2 is disappearing, t1 is being revealed.
    // t2 MUST keep old state. t1 gets NEW state.
    t2.style.backgroundColor = oldState.bg;
    t2.style.color = oldState.text;
    t1.style.backgroundColor = currentState.bg;
    t1.style.color = currentState.text;
  } else {
    // t2 is appearing, t1 is being covered.
    // t2 gets NEW state. t1 MUST keep old state.
    t2.style.backgroundColor = currentState.bg;
    t2.style.color = currentState.text;
    t1.style.backgroundColor = oldState.bg;
    t1.style.color = oldState.text;
  }
}

// Clock Logic (runs only while widget is visible, synced precisely to second boundaries)
function updateClock() {
  if (!isIdle) return;

  const now = new Date();
  const h = now.getHours();
  const m = now.getMinutes();
  const s = now.getSeconds();

  if (s !== lastTickSecond) {
    lastTickSecond = s;

    const hStr = String(h).padStart(2, '0');
    const mStr = String(m).padStart(2, '0');
    const sStr = String(s).padStart(2, '0');
    const timeString = `${hStr}:${mStr}:${sStr}`;
    time1El.textContent = timeString;
    time2El.textContent = timeString;

    // Animate every second
    if (clockTickCount === 0) {
      viewContainer.className = "overlay top-to-bottom";
      toggleColors('out');
    } else if (clockTickCount === 1) {
      viewContainer.className = "overlay right-to-left";
      toggleColors('in');
    } else if (clockTickCount === 2) {
      viewContainer.className = "overlay bottom-to-top";
      toggleColors('out');
    } else if (clockTickCount === 3) {
      viewContainer.className = "overlay left-to-right";
      toggleColors('in');
    }
    clockTickCount = (clockTickCount + 1) % 4;
  }

  const timeOfDay = getTimeOfDay(h);
  const slot = h * 3600 + m * 60 + s;

  // 10-second sync interval check
  if (s % 10 === 0 && !isPlayingVideo && lastTriggeredSlot !== slot) {
    lastTriggeredSlot = slot;
    if (m === 0 && s === 0) {
      triggerVideo('hour');
    } else {
      triggerVideo(timeOfDay);
    }
  }

  ensureAudioPlaying(timeOfDay, s, m);
}

function stopClock() {
  if (clockTimerId !== null) {
    clearTimeout(clockTimerId);
    clockTimerId = null;
  }
}

function scheduleNextTick() {
  if (!isIdle) return;
  const delay = 1000 - (Date.now() % 1000) + 5;
  clockTimerId = setTimeout(() => {
    clockTimerId = null;
    updateClock();
    scheduleNextTick();
  }, delay);
}

function startClock() {
  stopClock();
  lastTickSecond = -1;
  updateClock();
  scheduleNextTick();
}

function handleIdleStateChanged(nextIdle) {
  isIdle = Boolean(nextIdle);

  if (isIdle) {
    const hasVideos =
      mediaAssets.day_videos.length > 0 ||
      mediaAssets.night_videos.length > 0 ||
      mediaAssets.hour_videos.length > 0;
    const ready = !hasLoadedMedia || !hasVideos ? checkAndLoadMedia() : Promise.resolve();
    ready.then(() => {
      if (!isIdle) return;
      widgetContainer.classList.remove('hidden');
      startClock();
    });
  } else {
    stopClock();
    widgetContainer.classList.add('hidden');
    hideVideo(true);
    stopAudio(bgAudio1);
    stopAudio(bgAudio2);
    lastTriggeredSlot = -1;
    lastAudioMinute = -1;
    lastTickSecond = -1;
    hasStartedVideo = false;
  }
}

listen('volume-change', (event) => {
  applyVolume(event.payload);
});

listen('idle-state-changed', (event) => {
  handleIdleStateChanged(event.payload);
});

listen('assets-updated', () => {
  checkAndLoadMedia();
});

async function init() {
  await checkAndLoadMedia();
  try {
    const initial = await invoke("get_initial_settings");
    applyVolume(initial.volume);
    if (initial.is_visible) {
      handleIdleStateChanged(true);
    }
  } catch (error) {
    console.error("Failed to load initial settings:", error);
  }
}

init();
