<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, onDestroy } from "svelte";

  type TimerMode = "pomodoro" | "shortBreak" | "longBreak";

  interface Settings {
    pomodoroDuration: number;
    shortBreakDuration: number;
    longBreakDuration: number;
    sessionsUntilLongBreak: number;
  }

  interface Stats {
    completedPomodoros: number;
    completedShortBreaks: number;
    completedLongBreaks: number;
    totalMinutes: number;
  }

  // Estado principal
  let mode = $state<TimerMode>("pomodoro");
  let timeLeft = $state(25 * 60); // segundos
  let isRunning = $state(false);
  let isPaused = $state(false);

  // Configuración
  let settings = $state<Settings>({
    pomodoroDuration: 25,
    shortBreakDuration: 5,
    longBreakDuration: 15,
    sessionsUntilLongBreak: 4,
  });

  // Estadísticas
  let stats = $state<Stats>({
    completedPomodoros: 0,
    completedShortBreaks: 0,
    completedLongBreaks: 0,
    totalMinutes: 0,
  });

  let sessionsCompleted = $state(0);
  let showSettings = $state(false);
  let showStats = $state(false);

  let interval: number | undefined;

  // Cargar datos guardados
  onMount(async () => {
    await loadSettings();
    await loadStats();
    resetTimer();
  });

  onDestroy(() => {
    if (interval) clearInterval(interval);
  });

  async function loadSettings() {
    try {
      const savedSettings = await invoke<Settings>("load_settings");
      settings = savedSettings;
    } catch (error) {
      console.log("No settings found, using defaults");
    }
  }

  async function saveSettings() {
    try {
      await invoke("save_settings", { settings });
      showSettings = false;
      resetTimer();
    } catch (error) {
      console.error("Error saving settings:", error);
    }
  }

  async function loadStats() {
    try {
      const savedStats = await invoke<Stats>("load_stats");
      stats = savedStats;
    } catch (error) {
      console.log("No stats found, using defaults");
    }
  }

  async function saveStats() {
    try {
      await invoke("save_stats", { stats });
    } catch (error) {
      console.error("Error saving stats:", error);
    }
  }

  function getDuration(timerMode: TimerMode): number {
    switch (timerMode) {
      case "pomodoro":
        return settings.pomodoroDuration * 60;
      case "shortBreak":
        return settings.shortBreakDuration * 60;
      case "longBreak":
        return settings.longBreakDuration * 60;
    }
  }

  function resetTimer() {
    timeLeft = getDuration(mode);
    isRunning = false;
    isPaused = false;
    if (interval) clearInterval(interval);
  }

  function startTimer() {
    if (!isRunning) {
      isRunning = true;
      isPaused = false;

      interval = setInterval(() => {
        if (timeLeft > 0) {
          timeLeft--;
        } else {
          completeSession();
        }
      }, 1000);
    }
  }

  function pauseTimer() {
    isPaused = true;
    isRunning = false;
    if (interval) clearInterval(interval);
  }

  function stopTimer() {
    resetTimer();
  }

  async function completeSession() {
    if (interval) clearInterval(interval);
    isRunning = false;
    isPaused = false;

    // Actualizar estadísticas
    if (mode === "pomodoro") {
      stats.completedPomodoros++;
      stats.totalMinutes += settings.pomodoroDuration;
      sessionsCompleted++;
    } else if (mode === "shortBreak") {
      stats.completedShortBreaks++;
      stats.totalMinutes += settings.shortBreakDuration;
    } else if (mode === "longBreak") {
      stats.completedLongBreaks++;
      stats.totalMinutes += settings.longBreakDuration;
    }

    await saveStats();

    // Notificación y sonido
    await invoke("send_notification", {
      title: "¡Sesión completada! ",
      body: getCompletionMessage(),
    });

    await invoke("play_sound");

    // Cambiar automáticamente al siguiente modo
    autoSwitchMode();
  }

  function getCompletionMessage(): string {
    if (mode === "pomodoro") {
      return "¡Tiempo de descanso!  🎉";
    } else {
      return "¡Hora de trabajar! 💪";
    }
  }

  function autoSwitchMode() {
    if (mode === "pomodoro") {
      if (sessionsCompleted % settings.sessionsUntilLongBreak === 0) {
        switchMode("longBreak");
      } else {
        switchMode("shortBreak");
      }
    } else {
      switchMode("pomodoro");
    }
  }

  function switchMode(newMode: TimerMode) {
    mode = newMode;
    resetTimer();
  }

  function formatTime(seconds: number): string {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${mins.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
  }

  function getProgress(): number {
    const total = getDuration(mode);
    return ((total - timeLeft) / total) * 100;
  }

  function getModeLabel(timerMode: TimerMode): string {
    switch (timerMode) {
      case "pomodoro":
        return "Pomodoro";
      case "shortBreak":
        return "Descanso Corto";
      case "longBreak":
        return "Descanso Largo";
    }
  }

  function getModeColor(timerMode: TimerMode): string {
    switch (timerMode) {
      case "pomodoro":
        return "from-red-500 to-pink-500";
      case "shortBreak":
        return "from-green-500 to-teal-500";
      case "longBreak":
        return "from-blue-500 to-purple-500";
    }
  }

  async function resetStats() {
    if (confirm("¿Estás seguro de resetear todas las estadísticas?")) {
      stats = {
        completedPomodoros: 0,
        completedShortBreaks: 0,
        completedLongBreaks: 0,
        totalMinutes: 0,
      };
      sessionsCompleted = 0;
      await saveStats();
    }
  }
</script>

<main
  class="flex items-center justify-center min-h-screen bg-linear-to-br {getModeColor(
    mode,
  )} transition-all duration-700"
>
  <div
    class="bg-white/10 backdrop-blur-lg rounded-3xl shadow-2xl p-8 w-full max-w-lg mx-4"
  >
    <!-- Header -->
    <div class="flex justify-between items-center mb-8">
      <h1 class="text-white text-3xl font-bold">🍅 Pomodoro</h1>
      <div class="flex gap-3">
        <button
          onclick={() => (showStats = true)}
          class="text-white/80 hover:text-white hover:scale-110 p-2 transition-all text-2xl"
          title="Estadísticas"
          aria-label="Ver estadísticas"
        >
          📊
        </button>
        <button
          onclick={() => (showSettings = true)}
          class="text-white/80 hover:text-white hover:scale-110 p-2 transition-all text-2xl"
          title="Configuración"
          aria-label="Abrir configuración"
        >
          ⚙️
        </button>
      </div>
    </div>

    <!-- Mode Selector -->
    <div class="flex gap-2 mb-8">
      <button
        onclick={() => switchMode("pomodoro")}
        disabled={isRunning}
        class="flex-1 py-3 rounded-xl text-white font-medium transition-all {mode ===
        'pomodoro'
          ? 'bg-white/30 shadow-lg'
          : 'bg-white/10 hover:bg-white/20'} {isRunning
          ? 'opacity-50 cursor-not-allowed'
          : ''}"
      >
        Pomodoro
      </button>
      <button
        onclick={() => switchMode("shortBreak")}
        disabled={isRunning}
        class="flex-1 py-3 rounded-xl text-white font-medium transition-all {mode ===
        'shortBreak'
          ? 'bg-white/30 shadow-lg'
          : 'bg-white/10 hover:bg-white/20'} {isRunning
          ? 'opacity-50 cursor-not-allowed'
          : ''}"
      >
        Descanso
      </button>
      <button
        onclick={() => switchMode("longBreak")}
        disabled={isRunning}
        class="flex-1 py-3 rounded-xl text-white font-medium transition-all {mode ===
        'longBreak'
          ? 'bg-white/30 shadow-lg'
          : 'bg-white/10 hover:bg-white/20'} {isRunning
          ? 'opacity-50 cursor-not-allowed'
          : ''}"
      >
        D. Largo
      </button>
    </div>

    <!-- Timer Display -->
    <div class="relative mb-8 aspect-square max-w-sm mx-auto">
      <!-- Progress Ring -->
      <svg class="w-full h-full -rotate-90" viewBox="0 0 200 200">
        <circle
          cx="100"
          cy="100"
          r="85"
          stroke="white"
          stroke-opacity="0.2"
          stroke-width="10"
          fill="none"
        />
        <circle
          cx="100"
          cy="100"
          r="85"
          stroke="white"
          stroke-width="10"
          fill="none"
          stroke-dasharray="534.07"
          stroke-dashoffset={534.07 - (534.07 * getProgress()) / 100}
          stroke-linecap="round"
          class="transition-all duration-1000"
        />
      </svg>

      <!-- Time -->
      <div class="absolute inset-0 flex items-center justify-center">
        <div class="text-center">
          <div
            class="text-white text-6xl md:text-7xl font-bold mb-2 tabular-nums"
          >
            {formatTime(timeLeft)}
          </div>
          <div class="text-white/70 text-base font-medium">
            {getModeLabel(mode)}
          </div>
        </div>
      </div>
    </div>

    <!-- Controls -->
    <div class="flex gap-3 mb-6">
      {#if !isRunning && !isPaused}
        <button
          onclick={startTimer}
          class="flex-1 bg-white text-gray-900 py-4 rounded-xl font-bold text-lg hover:bg-gray-100 active:scale-95 transition-all shadow-lg"
        >
          ▶️ Iniciar
        </button>
      {:else if isRunning}
        <button
          onclick={pauseTimer}
          class="flex-1 bg-white text-gray-900 py-4 rounded-xl font-bold text-lg hover:bg-gray-100 active:scale-95 transition-all shadow-lg"
        >
          ⏸️ Pausar
        </button>
      {:else}
        <button
          onclick={startTimer}
          class="flex-1 bg-white text-gray-900 py-4 rounded-xl font-bold text-lg hover:bg-gray-100 active:scale-95 transition-all shadow-lg"
        >
          ▶️ Continuar
        </button>
      {/if}

      {#if isPaused || isRunning}
        <button
          onclick={stopTimer}
          class="bg-white/20 text-white px-6 py-4 rounded-xl font-bold text-lg hover:bg-white/30 active:scale-95 transition-all"
          title="Detener y resetear"
        >
          ⏹️
        </button>
      {/if}
    </div>

    <!-- Session Counter -->
    <div
      class="text-center text-white/80 text-sm bg-white/10 rounded-lg py-3 px-4"
    >
      <span class="font-medium">Sesiones:</span>
      {sessionsCompleted} / {settings.sessionsUntilLongBreak}
      <span class="text-white/60 mx-2">|</span>
      <span class="font-medium">Total:</span>
      {stats.totalMinutes} min
    </div>
  </div>

  <!-- Settings Modal -->
  {#if showSettings}
    <div
      class="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center p-4 z-50"
    >
      <div class="bg-white rounded-2xl p-6 w-full max-w-md shadow-2xl">
        <h2 class="text-2xl font-bold mb-6 text-gray-800">⚙️ Configuración</h2>

        <div class="space-y-4">
          <div>
            <label
              class="block text-sm font-medium mb-2 text-gray-700"
              for="pomodoro-duration"
            >
              🍅 Duración Pomodoro (minutos)
            </label>
            <input
              id="pomodoro-duration"
              type="number"
              bind:value={settings.pomodoroDuration}
              min="1"
              max="60"
              class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-red-500 focus:border-transparent"
            />
          </div>

          <div>
            <label
              class="block text-sm font-medium mb-2 text-gray-700"
              for="short-break-duration"
            >
              ☕ Descanso Corto (minutos)
            </label>
            <input
              id="short-break-duration"
              type="number"
              bind:value={settings.shortBreakDuration}
              min="1"
              max="30"
              class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-green-500 focus:border-transparent"
            />
          </div>

          <div>
            <label
              class="block text-sm font-medium mb-2 text-gray-700"
              for="long-break-duration"
            >
              🌴 Descanso Largo (minutos)
            </label>
            <input
              id="long-break-duration"
              type="number"
              bind:value={settings.longBreakDuration}
              min="1"
              max="60"
              class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            />
          </div>

          <div>
            <label
              class="block text-sm font-medium mb-2 text-gray-700"
              for="sessions-until-long-break"
            >
              🔄 Pomodoros hasta descanso largo
            </label>
            <input
              id="sessions-until-long-break"
              type="number"
              bind:value={settings.sessionsUntilLongBreak}
              min="2"
              max="10"
              class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-purple-500 focus:border-transparent"
            />
          </div>
        </div>

        <div class="flex gap-3 mt-6">
          <button
            onclick={saveSettings}
            class="flex-1 bg-blue-500 text-white py-3 rounded-lg hover:bg-blue-600 active:scale-95 transition-all font-medium shadow-lg"
          >
            💾 Guardar
          </button>
          <button
            onclick={() => (showSettings = false)}
            class="flex-1 bg-gray-200 text-gray-700 py-3 rounded-lg hover:bg-gray-300 active:scale-95 transition-all font-medium"
          >
            ✖️ Cancelar
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Stats Modal -->
  {#if showStats}
    <div
      class="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center p-4 z-50"
    >
      <div class="bg-white rounded-2xl p-6 w-full max-w-md shadow-2xl">
        <h2 class="text-2xl font-bold mb-6 text-gray-800">📊 Estadísticas</h2>

        <div class="space-y-3">
          <div
            class="flex justify-between items-center p-4 bg-red-50 rounded-lg border border-red-100"
          >
            <span class="font-medium text-gray-700">🍅 Pomodoros</span>
            <span class="text-3xl font-bold text-red-600"
              >{stats.completedPomodoros}</span
            >
          </div>

          <div
            class="flex justify-between items-center p-4 bg-green-50 rounded-lg border border-green-100"
          >
            <span class="font-medium text-gray-700">☕ Descansos cortos</span>
            <span class="text-3xl font-bold text-green-600"
              >{stats.completedShortBreaks}</span
            >
          </div>

          <div
            class="flex justify-between items-center p-4 bg-blue-50 rounded-lg border border-blue-100"
          >
            <span class="font-medium text-gray-700">🌴 Descansos largos</span>
            <span class="text-3xl font-bold text-blue-600"
              >{stats.completedLongBreaks}</span
            >
          </div>

          <div
            class="flex justify-between items-center p-4 bg-purple-50 rounded-lg border border-purple-100"
          >
            <span class="font-medium text-gray-700">⏱️ Minutos totales</span>
            <span class="text-3xl font-bold text-purple-600"
              >{stats.totalMinutes}</span
            >
          </div>
        </div>

        <div class="flex gap-3 mt-6">
          <button
            onclick={resetStats}
            class="flex-1 bg-red-500 text-white py-3 rounded-lg hover:bg-red-600 active:scale-95 transition-all font-medium shadow-lg"
          >
            🗑️ Resetear
          </button>
          <button
            onclick={() => (showStats = false)}
            class="flex-1 bg-gray-200 text-gray-700 py-3 rounded-lg hover:bg-gray-300 active:scale-95 transition-all font-medium"
          >
            ✖️ Cerrar
          </button>
        </div>
      </div>
    </div>
  {/if}
</main>
