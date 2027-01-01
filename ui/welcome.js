/* Short first-run welcome. */
let welcomeActive = false;
let welcomePaused = false;
let welcomeFinishing = false;
let welcomeMicTimer = null;
let welcomeKeyTimer = null;
let welcomeAdvanceTimer = null;
let welcomeQueue = Promise.resolve();
let welcomeMicHeard = false;
let welcomeAttempted = false;
let welcomeRecording = false;
let welcomeTextBase = "";
let welcomeEngineTimer = null;
let welcomeEnginePolling = false;

function welcomeCall(cmd, args) {
  if (!hasTauri) return Promise.resolve(null);
  welcomeQueue = welcomeQueue.catch(() => {}).then(() => invoke(cmd, args));
  return welcomeQueue;
}

function clearWelcomeTimers() {
  clearTimeout(welcomeMicTimer);
  clearTimeout(welcomeKeyTimer);
  clearTimeout(welcomeAdvanceTimer);
  welcomeMicTimer = welcomeKeyTimer = welcomeAdvanceTimer = null;
}

function welcomeSetError(el, message) {
  el.replaceChildren();
  const line = document.createElement("span");
  line.className = "error-line";
  line.innerHTML = ALERT_ICON + "<span></span>";
  line.querySelector("span").textContent = message;
  el.appendChild(line);
}

function renderWelcomeEngine() {
  const el = $("welcomeLoading");
  if (!el) return;
  const engine = appState.engine || {};
  const text = $("welcomeLoadingText");
  el.classList.toggle("has-error", !!engine.error);
  if (engine.error) {
    el.classList.remove("hidden");
    text.textContent = "Murmur couldn't get ready. Close Murmur from the icon near the clock and open it again.";
  } else if (!engine.ready) {
    el.classList.remove("hidden");
    if (engine.slow) {
      text.textContent = "This is taking a little longer than usual. You can keep going while Murmur gets ready.";
    } else {
      text.textContent = "Getting Murmur ready. This only takes a moment…";
    }
  } else {
    el.classList.add("hidden");
  }
}

function startWelcomeEnginePolling() {
  if (!hasTauri || welcomeEnginePolling) return;
  welcomeEnginePolling = true;
  const started = Date.now();
  clearInterval(welcomeEngineTimer);
  const check = async () => {
    if (!welcomeActive) {
      clearInterval(welcomeEngineTimer);
      welcomeEnginePolling = false;
      return;
    }
    try {
      const status = await invoke("get_engine_status");
      if (status) {
        if (!status.ready && !status.error && Date.now() - started > 10000) status.slow = true;
        renderEngineStatus(status);
      }
      if (status && (status.ready || status.error)) {
        clearInterval(welcomeEngineTimer);
        welcomeEnginePolling = false;
      }
    } catch (e) {
      console.error(e);
    }
  };
  welcomeEngineTimer = setInterval(check, 1000);
  check();
}

function welcomeKeyPhrase(hk) {
  if (hk === "raw_copilot") return "the Copilot key";
  if (hk === "right_ctrl_alone") return "Right Ctrl";
  if (hk === "left_ctrl_alone") return "Left Ctrl";
  if (hk && typeof hk === "object") return "your chosen key";
  return hotkeyDisplayName(hk);
}

function renderWelcomeKeys() {
  const hk = appState.settings.hotkey || "raw_copilot";
  const label = hk === "raw_copilot" ? "Copilot" : hk === "right_ctrl_alone" ? "Ctrl" : hotkeyDisplayName(hk);
  $("welcomeKeyLabel").textContent = label;
  $("welcomeKeyIcon").classList.toggle("hidden", hk !== "raw_copilot");
  $("welcomeKey").classList.toggle("wide", label.length > 8);
  if (welcomeStep === 2) {
    $("welcomeTitle").textContent = "Hold " + welcomeKeyPhrase(hk) + " and say something";
  }
  $("welcomeNoCopilot").classList.toggle(
    "hidden",
    hk !== "raw_copilot" || !$("welcomeKeyFallback").classList.contains("hidden")
  );
  $("welcomeUseCopilot").classList.toggle("hidden", hk !== "right_ctrl_alone");
  if (hk !== "raw_copilot") {
    $("welcomeKeyFallback").classList.add("hidden");
  }
}

function showWelcomeKeyFallback() {
  if (!welcomeActive || welcomeStep !== 2) return;
  if ((appState.settings.hotkey || "raw_copilot") !== "raw_copilot") return;
  $("welcomeKeyFallback").classList.remove("hidden");
  $("welcomeNoCopilot").classList.add("hidden");
}

function showWelcomeMicFallback(failed) {
  if (!welcomeActive || welcomeStep !== 1) return;
  $("welcomeMicFallback").classList.remove("hidden");
  welcomeSetError(
    $("welcomeMicStatus"),
    failed ? "We couldn't use this microphone" : "We haven't heard anything yet"
  );
  $("welcomeMicHint").textContent = "Choose another microphone below, or try again.";
  if (hasTauri) {
    invoke("list_mics").then((mics) => {
      if (mics && welcomeActive && welcomeStep === 1) {
        appState.mics = mics;
        populateMics(mics, appState.settings.mic_device);
        updateWelcomeMicOptions();
      }
    }).catch(() => {});
  }
}

function updateWelcomeMicOptions() {
  const first = $("welcomeMic").options[0];
  if (first) first.textContent = "My computer's usual microphone";
}

function welcomeMicLevel(level) {
  if (!welcomeActive || welcomePaused || welcomeStep !== 1) return;
  updateMeter($("welcomeMicMeter"), level);
  if (level >= 0.08 && !welcomeMicHeard) {
    welcomeMicHeard = true;
    clearTimeout(welcomeMicTimer);
    $("welcomeMicStatus").innerHTML = '<span class="welcome-success">' + SVG.check + "<span>We can hear you</span></span>";
    $("welcomeMicHint").textContent = "Your microphone is working.";
  }
}

function startWelcomeMic() {
  clearTimeout(welcomeMicTimer);
  welcomeMicHeard = false;
  $("welcomeMicFallback").classList.add("hidden");
  $("welcomeMicStatus").textContent = "Say “hello” to test your microphone";
  $("welcomeMicHint").textContent = appState.settings.mic_device
    ? "We're using the microphone you chose."
    : "We're using your computer's usual microphone.";
  updateMeter($("welcomeMicMeter"), 0);
  if (!hasTauri) {
    welcomeMicTimer = setTimeout(() => showWelcomeMicFallback(false), 4500);
    return;
  }
  const device = appState.settings.mic_device || null;
  welcomeCall("stop_mic_test").catch(() => {});
  welcomeCall("start_mic_test", { device }).then(() => {
    if (!welcomeActive || welcomePaused || welcomeStep !== 1) return;
    welcomeMicTimer = setTimeout(() => {
      if (!welcomeMicHeard) showWelcomeMicFallback(false);
    }, 4500);
  }).catch(() => showWelcomeMicFallback(true));
}

function setWelcomeTranscript(text) {
  const el = $("welcomeTryText");
  const value = (text || "").trim();
  el.textContent = value || "Your words will appear here…";
  el.classList.toggle("placeholder", !value);
  $("welcomeTryBox").classList.toggle("has-text", !!value);
}

function armWelcomeKeyTimer() {
  clearTimeout(welcomeKeyTimer);
  welcomeKeyTimer = setTimeout(() => {
    if (welcomeActive && welcomeStep === 2 && !welcomeAttempted) showWelcomeKeyFallback();
  }, 8000);
}

function renderWelcomeStep(step) {
  clearWelcomeTimers();
  if (![1, 2, 3].includes(step)) step = 1;
  welcomeStep = step;
  welcomePaused = false;
  [1, 2, 3].forEach((n) => {
    $("wPill" + n).className = "step-pill" + (n < step ? " done" : n === step ? " current" : "");
    $("welcomeStep" + n).classList.toggle("hidden", n !== step);
  });
  $("wStepLabel").textContent = "Step " + step + " of 3";
  $("welcomeBackBtn").classList.toggle("hidden", step === 1);
  $("welcomeSkipBtn").classList.toggle("hidden", step === 3);
  $("welcomeKey").classList.remove("listening");
  welcomeRecording = false;

  if (hasTauri) {
    welcomeCall("set_welcome_mode", { step }).catch(console.error);
    welcomeCall("stop_mic_test").catch(console.error);
  }

  if (step === 1) {
    $("welcomeTitle").textContent = "Welcome to Murmur";
    $("welcomeSub").textContent = "Murmur types what you say into any app, even without internet.";
    $("welcomeSub").classList.remove("hidden");
    $("welcomeNextBtn").textContent = "Continue";
    startWelcomeMic();
  } else if (step === 2) {
    $("welcomeSub").textContent = "Keep holding the key while you speak, then let go.";
    $("welcomeSub").classList.remove("hidden");
    $("welcomeNextBtn").textContent = "Skip this try";
    welcomeAttempted = false;
    welcomeTextBase = "";
    setWelcomeTranscript("");
    $("welcomeTryStatus").textContent = "";
    $("welcomeKeyFallback").classList.add("hidden");
    renderWelcomeKeys();
    armWelcomeKeyTimer();
  } else {
    $("welcomeTitle").textContent = "You're set";
    $("welcomeSub").classList.add("hidden");
    const key = welcomeKeyPhrase(appState.settings.hotkey);
    const notes = appState.settings.notes_hotkey;
    const notesText = notes === "disabled"
      ? "click the Murmur icon near the clock to open your Notes."
      : "press " + notesHotkeyDisplay(notes).replace(/\+/g, " + ") + " to open your Notes.";
    $("welcomeDoneLine").textContent =
      "Double-tap " + key + " to talk hands-free, or " + notesText;
    $("welcomeNextBtn").textContent = "Done";
  }
  renderWelcomeEngine();
  $("welcomeTitle").focus({ preventScroll: true });
}

function openWelcomeModal(step = 1) {
  if (!hasTauri || !welcomeActive) {
    stopProbeUI();
    if (micTestActive) stopMicTestUI();
  }
  welcomeActive = true;
  welcomeFinishing = false;
  $("welcomeNextBtn").disabled = false;
  populateMics(appState.mics, appState.settings.mic_device);
  updateWelcomeMicOptions();
  $("welcomeModal").classList.add("visible");
  const shell = document.querySelector(".app-shell");
  if (shell) shell.inert = true;
  renderWelcomeStep(step);
  startWelcomeEnginePolling();
}

async function finishWelcome(hideToTray) {
  if (!welcomeActive || welcomeFinishing) return;
  welcomeFinishing = true;
  clearWelcomeTimers();
  $("welcomeNextBtn").disabled = true;
  try {
    if (hasTauri) {
      const saved = await welcomeCall("finish_welcome", { hideToTray: !!hideToTray });
      if (saved) appState.settings = saved;
    } else {
      appState.settings.onboarding_done = true;
    }
  } catch (e) {
    welcomeFinishing = false;
    $("welcomeNextBtn").disabled = false;
    console.error(e);
    showToast("Couldn't save your setup. Please try again.", true);
    renderWelcomeStep(welcomeStep);
    return;
  }
  welcomeActive = false;
  clearInterval(welcomeEngineTimer);
  welcomeEnginePolling = false;
  $("welcomeModal").classList.remove("visible");
  const shell = document.querySelector(".app-shell");
  if (shell) shell.inert = false;
  micTestActive = false;
  $("micTestBtn").textContent = "Test mic";
  populateSettingsUI(appState.settings);
  $("welcomeNextBtn").disabled = false;
  welcomeFinishing = false;
}

function handleWelcomeDictation(d) {
  if (!welcomeActive || welcomeStep !== 2) return;
  clearTimeout(welcomeAdvanceTimer);
  const status = $("welcomeTryStatus");
  if (d.error) {
    welcomeRecording = false;
    $("welcomeKey").classList.remove("listening");
    welcomeSetError(status, d.error);
    if (!welcomeTextBase) {
      welcomeAttempted = false;
      armWelcomeKeyTimer();
    }
    return;
  }
  if (d.active) {
    welcomeAttempted = true;
    welcomeRecording = true;
    clearTimeout(welcomeKeyTimer);
    const processing = d.phase === "processing";
    $("welcomeKey").classList.toggle("listening", !processing);
    if (d.live_text) setWelcomeTranscript([welcomeTextBase, d.live_text.trim()].filter(Boolean).join(" "));
    status.textContent = processing ? "Writing down your words…" : "Listening… let go when you're done.";
    return;
  }
  welcomeRecording = false;
  $("welcomeKey").classList.remove("listening");
  const finalText = (d.final_text || "").trim();
  if (finalText) {
    welcomeTextBase = [welcomeTextBase, finalText].filter(Boolean).join(" ");
    setWelcomeTranscript(welcomeTextBase);
    status.innerHTML = '<span class="welcome-success">' + SVG.check + "<span>That worked!</span></span>";
    $("welcomeNextBtn").textContent = "Continue";
    welcomeAdvanceTimer = setTimeout(() => {
      if (welcomeActive && !welcomePaused && welcomeStep === 2) renderWelcomeStep(3);
    }, 1800);
  } else {
    setWelcomeTranscript(welcomeTextBase);
    status.textContent = d.final_text === null
      ? "Cancelled. Hold the key to try again."
      : "We didn't catch that. Hold the key and try again.";
    if (!welcomeTextBase) {
      welcomeAttempted = false;
      armWelcomeKeyTimer();
    }
  }
}

function handleWelcomeSettings(settings) {
  if (!settings) return;
  appState.settings = settings;
  updateHotkeyLabels(settings);
  populateSettingsUI(settings);
  if (welcomeActive) {
    renderWelcomeKeys();
    updateWelcomeMicOptions();
  }
}

function bindWelcomeEvents() {
  $("welcomeSkipBtn").addEventListener("click", () => finishWelcome(false));
  $("welcomeBackBtn").addEventListener("click", () => {
    if (welcomeStep > 1 && !welcomeFinishing) renderWelcomeStep(welcomeStep - 1);
  });
  $("welcomeNextBtn").addEventListener("click", () => {
    if (welcomeFinishing) return;
    if (welcomeStep < 3) renderWelcomeStep(welcomeStep + 1);
    else finishWelcome(true);
  });
  $("welcomeMic").addEventListener("change", async () => {
    const device = $("welcomeMic").value || null;
    try {
      if (hasTauri) {
        const saved = await welcomeCall("change_welcome_options", {
          micDevice: device, changeMic: true, hotkey: null,
        });
        handleWelcomeSettings(saved);
      } else {
        appState.settings.mic_device = device;
      }
      if (welcomeActive && welcomeStep === 1) startWelcomeMic();
    } catch (e) {
      showWelcomeMicFallback(true);
    }
  });
  $("welcomeMicRetry").addEventListener("click", startWelcomeMic);
  $("welcomeNoCopilot").addEventListener("click", showWelcomeKeyFallback);
  $("welcomeUseCopilot").addEventListener("click", async () => {
    try {
      if (hasTauri) {
        const saved = await welcomeCall("change_welcome_options", {
          micDevice: null, changeMic: false, hotkey: "raw_copilot",
        });
        handleWelcomeSettings(saved);
      } else {
        appState.settings.hotkey = "raw_copilot";
      }
      renderWelcomeKeys();
      welcomeAttempted = false;
      armWelcomeKeyTimer();
    } catch (e) {
      showToast("Couldn't change the key. Please try again.", true);
    }
  });
  $("rerunWelcomeBtn").addEventListener("click", () => {
    if ($("settingsSaveMeta").textContent === "Unsaved changes") {
      showToast("Save your changes first, then you can run the welcome guide again.");
      return;
    }
    if (notesRecording || notesProcessing) {
      showToast("Finish dictating first, then run the welcome guide again.");
      return;
    }
    openWelcomeModal(1);
  });
  window.addEventListener("focus", () => {
    if (welcomeActive && welcomePaused) renderWelcomeStep(welcomeStep);
  });
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden && welcomeActive && welcomePaused) renderWelcomeStep(welcomeStep);
  });
}

function pauseWelcome() {
  if (!welcomeActive) return;
  clearWelcomeTimers();
  welcomePaused = true;
  welcomeRecording = false;
  updateMeter($("welcomeMicMeter"), 0);
}
