<template>
  <div class="learning-panel">
    <div class="panel-header">
      <h2>{{ t('learning_mode') }}</h2>
      <div class="progress-bar">
        <div class="progress-fill" :style="{ width: store.progress + '%' }" />
        <span class="progress-text">{{ store.progress }}%</span>
      </div>
    </div>

    <!-- 章节列表 -->
    <div class="chapter-list">
      <button
        v-for="(ch, idx) in store.chapters"
        :key="ch.id"
        :class="['chapter-btn', {
          active: idx === store.currentChapterIndex,
          done: store.isChapterDone(ch.id),
        }]"
        @click="store.selectChapter(idx)"
      >
        <span class="ch-num">{{ idx + 1 }}</span>
        <span class="ch-title">{{ ch.titleZh }}</span>
        <span class="ch-check" v-if="store.isChapterDone(ch.id)">✅</span>
      </button>
    </div>

    <!-- 章节内容 -->
    <div class="chapter-content" v-if="store.currentChapter">
      <h3>{{ store.currentChapter.titleZh }}</h3>
      <div class="content-body" v-html="store.currentChapter.contentZh" />
    </div>

    <!-- 练习题区域 -->
    <div class="puzzle-area" v-if="store.currentPuzzle">
      <div class="puzzle-header">
        <span class="puzzle-title">{{ t('puzzle_title') }} {{ store.currentPuzzleIndex + 1 }}/{{ store.currentChapter?.puzzles.length }}</span>
        <button class="next-btn" @click="store.nextPuzzle">{{ t('puzzle_next') }}</button>
      </div>
      <p class="puzzle-desc">{{ store.currentPuzzle.descZh }}</p>
      <canvas
        ref="puzzleCanvas"
        class="puzzle-board"
        @click="handlePuzzleClick"
      />
      <div class="puzzle-feedback" ref="feedbackEl">
        {{ feedbackText }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue';
import { useLearningStore } from '@/stores/learning';
import { useCanvasRenderer } from '@/composables/useCanvasRenderer';
import { BOARD_SIZE, Stone } from '@/types';

const store = useLearningStore();
const puzzleCanvas = ref<HTMLCanvasElement | null>(null);
const feedbackEl = ref<HTMLDivElement | null>(null);
const feedbackText = ref('');

const t = (key: string) => {
  const map: Record<string, string> = {
    learning_mode: '学习模式',
    puzzle_title: '练习题',
    puzzle_next: '下一题',
    puzzle_correct: '✅ 正确！',
    puzzle_wrong: '❌ 不正确，再试试！',
  };
  return map[key] ?? key;
};

const { init, render, pixelToBoard } = useCanvasRenderer(puzzleCanvas.value, {
  cellSize: 24,
  padding: 20,
  bgColor: '#1a1a2e',
  lineColor: '#4a4a7a',
  blackColor: '#0a0a1a',
  whiteColor: '#e8e8f0',
  starColor: '#7ec8e3',
  lastMoveColor: '#ff6b6b',
  hintColor: '#ffd93d',
});

onMounted(() => {
  init();
  renderPuzzle();
});

watch(
  () => store.currentPuzzle,
  () => {
    feedbackText.value = '';
    renderPuzzle();
  },
);

function renderPuzzle() {
  const puzzle = store.currentPuzzle;
  if (!puzzle || !puzzleCanvas.value) return;

  const board: Stone[][] = Array.from(
    { length: BOARD_SIZE },
    () => Array.from({ length: BOARD_SIZE }, () => Stone.Empty),
  );
  for (const s of puzzle.setup) {
    board[s.r][s.c] = s.stone;
  }
  render(board);
}

function handlePuzzleClick(event: MouseEvent) {
  const puzzle = store.currentPuzzle;
  if (!puzzle) return;

  const pos = pixelToBoard(event.clientX, event.clientY);
  if (!pos) return;

  const isCorrect = puzzle.correctMoves.some(
    (m) => m.r === pos.r && m.c === pos.c,
  );

  if (isCorrect) {
    feedbackText.value = t('puzzle_correct') + ' ' + (puzzle.explanationZh ?? '');
    store.markPuzzleDone(puzzle.id);
  } else {
    feedbackText.value = t('puzzle_wrong');
  }
}
</script>

<style scoped>
.learning-panel {
  width: 320px;
  background: #2a2a3e;
  border: 1px solid #3a3a5a;
  border-radius: 8px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-height: 80vh;
  overflow-y: auto;
}

.panel-header h2 {
  color: #7ec8e3;
  font-size: 1.1rem;
  margin-bottom: 8px;
}

.progress-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  background: #1a1a2e;
  border-radius: 6px;
  height: 20px;
  padding: 0 4px;
}
.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, #7ec8e3, #ffd93d);
  border-radius: 4px;
  transition: width 0.5s;
}
.progress-text {
  font-size: 0.75rem;
  color: #e0e0f0;
  font-weight: bold;
}

.chapter-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.chapter-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border: 1px solid #3a3a5a;
  border-radius: 6px;
  background: transparent;
  color: #a0a0c0;
  cursor: pointer;
  transition: all 0.2s;
}
.chapter-btn:hover { background: #3a3a5a; }
.chapter-btn.active { background: #7ec8e3; color: #1a1a2e; }
.chapter-btn.done { border-color: #ffd93d; }
.ch-num {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: #3a3a5a;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 0.75rem;
  font-weight: bold;
}
.chapter-btn.active .ch-num { background: #1a1a2e; color: #7ec8e3; }

.chapter-content {
  background: #1a1a2e;
  border-radius: 6px;
  padding: 12px;
  color: #e0e0f0;
}
.chapter-content h3 { color: #ffd93d; margin-bottom: 8px; }
.content-body { font-size: 0.85rem; line-height: 1.6; }

.puzzle-area {
  background: #1a1a2e;
  border-radius: 6px;
  padding: 12px;
}
.puzzle-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}
.puzzle-title { color: #7ec8e3; font-size: 0.85rem; }
.next-btn {
  padding: 4px 12px;
  border: 1px solid #7ec8e3;
  border-radius: 4px;
  background: transparent;
  color: #7ec8e3;
  cursor: pointer;
  font-size: 0.8rem;
}
.next-btn:hover { background: #7ec8e3; color: #1a1a2e; }

.puzzle-desc {
  font-size: 0.85rem;
  color: #e0e0f0;
  margin-bottom: 8px;
}

.puzzle-board {
  cursor: pointer;
  border-radius: 4px;
  width: 100%;
}

.puzzle-feedback {
  margin-top: 8px;
  padding: 8px;
  border-radius: 4px;
  font-size: 0.85rem;
  min-height: 20px;
}
.puzzle-feedback:not(:empty) {
  background: #3a3a5a;
  color: #ffd93d;
}
</style>
