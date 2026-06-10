import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import type { Chapter, Lang } from '@/types';
import { LEARNING_DATA } from '@/data/learning';

/// 学习系统状态
export const useLearningStore = defineStore('learning', () => {
  const chapters = ref<Chapter[]>([]);
  const currentChapterIndex = ref(0);
  const currentPuzzleIndex = ref(0);
  const completedChapters = ref<Set<string>>(new Set());
  const completedPuzzles = ref<Map<string, boolean>>(new Map());
  const lang = ref<Lang>('zh');

  // 自动加载内置学习数据
  chapters.value = LEARNING_DATA;

  const currentChapter = computed(() => chapters.value[currentChapterIndex.value] ?? null);
  const currentPuzzle = computed(() => {
    const ch = currentChapter.value;
    if (!ch || ch.puzzles.length === 0) return null;
    return ch.puzzles[currentPuzzleIndex.value] ?? null;
  });
  const progress = computed(() => {
    const totalChapters = chapters.value.length;
    if (totalChapters === 0) return 0;
    
    // 1. 计算章节阅读进度（占 40% 权重）
    const completedChaptersCount = completedChapters.value.size;
    const chapterWeight = 40;
    const chapterScore = (completedChaptersCount / totalChapters) * chapterWeight;
    
    // 2. 计算练习题完成进度（占 60% 权重）
    let totalPuzzles = 0;
    let completedPuzzlesCount = 0;
    chapters.value.forEach(ch => {
      totalPuzzles += ch.puzzles.length;
      ch.puzzles.forEach(p => {
        if (completedPuzzles.value.get(p.id) === true) {
          completedPuzzlesCount++;
        }
      });
    });
    
    const puzzleWeight = 60;
    const puzzleScore = totalPuzzles === 0 ? 0 : (completedPuzzlesCount / totalPuzzles) * puzzleWeight;
    
    return Math.round(chapterScore + puzzleScore);
  });

  function selectChapter(index: number) {
    currentChapterIndex.value = index;
    currentPuzzleIndex.value = 0;
    
    // 自动将当前选中的章节理论内容标记为“已学”
    const ch = chapters.value[index];
    if (ch) {
      completedChapters.value.add(ch.id);
      persistProgress();
    }
  }

  function nextPuzzle() {
    const ch = currentChapter.value;
    if (ch && currentPuzzleIndex.value < ch.puzzles.length - 1) {
      currentPuzzleIndex.value++;
    }
  }

  function markChapterDone(id: string) {
    completedChapters.value.add(id);
    persistProgress();
  }

  function markPuzzleDone(id: string) {
    completedPuzzles.value.set(id, true);
    
    // 检查当前章节的所有题目是否都已经做完，做完则该章自动标记为已完成
    const currentCh = currentChapter.value;
    if (currentCh) {
      const allDone = currentCh.puzzles.every(p => completedPuzzles.value.get(p.id) === true);
      if (allDone) {
        completedChapters.value.add(currentCh.id);
      }
    }
    
    persistProgress();
  }

  function isChapterDone(id: string): boolean {
    return completedChapters.value.has(id);
  }

  function isPuzzleDone(id: string): boolean {
    return completedPuzzles.value.get(id) ?? false;
  }

  function persistProgress() {
    try {
      localStorage.setItem(
        'wuziqi_chapters',
        JSON.stringify([...completedChapters.value]),
      );
      localStorage.setItem(
        'wuziqi_puzzles',
        JSON.stringify([...completedPuzzles.value.entries()]),
      );
    } catch {}
  }

  function loadProgress() {
    try {
      const ch = localStorage.getItem('wuziqi_chapters');
      if (ch) {
        const parsed: string[] = JSON.parse(ch);
        parsed.forEach((id: string) => completedChapters.value.add(id));
      }
      const pz = localStorage.getItem('wuziqi_puzzles');
      if (pz) {
        const parsed: [string, boolean][] = JSON.parse(pz);
        parsed.forEach(([id, done]) => completedPuzzles.value.set(id, done));
      }
      const savedLang = localStorage.getItem('wuziqi_lang');
      if (savedLang === 'en' || savedLang === 'zh') {
        lang.value = savedLang as Lang;
      }
    } catch {}
  }

  function setLang(l: Lang) {
    lang.value = l;
    try { localStorage.setItem('wuziqi_lang', l); } catch {}
  }

  return {
    chapters, currentChapterIndex, currentPuzzleIndex,
    completedChapters, completedPuzzles, lang,
    currentChapter, currentPuzzle, progress,
    selectChapter, nextPuzzle,
    markChapterDone, markPuzzleDone,
    isChapterDone, isPuzzleDone,
    persistProgress, loadProgress, setLang,
  };
});
