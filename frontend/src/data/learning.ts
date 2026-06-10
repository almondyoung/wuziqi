/// 五子棋学习系统 — 10 章完整教程 + 练习题
import type { Chapter, Position, SetupStone } from '@/types';
import { Stone } from '@/types';

/// 练习题中的位置
function pos(r: number, c: number): Position {
  return { r, c };
}

/// 布置棋子
function s(r: number, c: number, stone: Stone): SetupStone {
  return { r, c, stone };
}

const B = Stone.Black;
const W = Stone.White;

/// 10 章完整学习数据
export const LEARNING_DATA: Chapter[] = [
  // ============================================================
  // 第 1 章：认识棋盘与基本规则
  // ============================================================
  {
    id: 'ch01',
    titleZh: '认识棋盘与基本规则',
    titleEn: 'Board & Basic Rules',
    order: 1,
    puzzles: [
      {
        id: 'p101',
        descZh: '棋盘有多少个交叉点？点击棋盘正中央的天元位置。',
        descEn: 'How many intersections on the board? Click the center point (Tengen).',
        setup: [],
        correctMoves: [pos(7, 7)],
        explanationZh: '五子棋棋盘 15×15 共 225 个交叉点，正中央称为"天元"。',
        explanationEn: 'The Gomoku board has 15×15 = 225 intersections. The center is called "Tengen".',
      },
      {
        id: 'p102',
        descZh: '棋盘坐标：横向为 A-O（字母），纵向为 1-15（数字）。点击(A,1)即左上角。',
        descEn: 'Board coordinates: columns A-O, rows 1-15. Click the top-left corner (A,1).',
        setup: [],
        correctMoves: [pos(0, 0)],
        explanationZh: '左上角坐标为 (0,0)，横向 A 列，纵向 1 行。',
        explanationEn: 'Top-left corner is (0,0), column A, row 1.',
      },
      {
        id: 'p103',
        descZh: '点击棋盘右下角 (O,15)。',
        descEn: 'Click the bottom-right corner (O,15).',
        setup: [],
        correctMoves: [pos(14, 14)],
        explanationZh: '右下角坐标为 (14,14)，横向 O 列，纵向 15 行。',
        explanationEn: 'Bottom-right corner is (14,14), column O, row 15.',
      },
      {
        id: 'p104',
        descZh: '黑方先手，点击天元位置下第一步黑棋。',
        descEn: 'Black moves first. Place the first black stone at Tengen.',
        setup: [],
        correctMoves: [pos(7, 7)],
        explanationZh: '黑方先手是五子棋的惯例，天元是开局最常用的位置。',
        explanationEn: 'Black moves first by convention. Tengen is the most common opening move.',
      },
    ],
    contentZh: `
<h3>棋盘</h3>
<p>五子棋使用 15×15 的棋盘，共 225 个交叉点。横向 A-O（15列），纵向 1-15（15行）。</p>

<h3>棋子</h3>
<p>黑白两色，黑方先手。棋子落在交叉点上。</p>

<h3>胜利条件</h3>
<p>任意一方在横、竖、斜任意方向上形成连续 5 枚同色棋子即获胜。</p>

<h3>禁手规则（简介）</h3>
<p>为平衡黑方先手优势，黑方禁止下出"三三""四四""长连"等禁手点。白方无禁手限制。</p>

<h3>基本礼仪</h3>
<ul>
  <li>落子无悔（正式比赛）</li>
  <li>思考时不要触碰棋盘</li>
  <li>观棋不语</li>
</ul>
    `,
  },

  // ============================================================
  // 第 2 章：基础棋型识别
  // ============================================================
  {
    id: 'ch02',
    titleZh: '基础棋型识别',
    titleEn: 'Basic Pattern Recognition',
    order: 2,
    puzzles: [
      {
        id: 'p201',
        descZh: '识别五连：黑方已经形成横向五连，点击任意一枚黑子确认。',
        descEn: 'Identify five in a row: Black has formed a horizontal five. Click any black stone.',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, B),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '横向连续 5 枚黑子即为五连，黑方获胜！',
        explanationEn: '5 black stones in a horizontal line = Five in a row! Black wins!',
      },
      {
        id: 'p202',
        descZh: '识别活四：黑方有四枚连续棋子，两端均空，点击确认这个棋型。',
        descEn: 'Identify open four: Black has 4 stones with both ends open. Click to confirm.',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '活四：四枚连续棋子且两端均空，下一步即可形成五连，是非常强的威胁。',
        explanationEn: 'Open four: 4 stones in a row with both ends open. Very strong threat.',
      },
      {
        id: 'p203',
        descZh: '识别冲四：黑方有四枚连续棋子，一端被堵。点击确认。',
        descEn: 'Identify four: Black has 4 stones with one end blocked. Click to confirm.',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, W),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '冲四：四枚连续棋子但一端被对手堵住，只能从另一端形成五连。',
        explanationEn: 'Four: 4 stones in a row but one end blocked by opponent.',
      },
      {
        id: 'p204',
        descZh: '识别活三：黑方有三枚连续棋子，两端均空。点击确认。',
        descEn: 'Identify open three: Black has 3 stones with both ends open. Click.',
        setup: [
          s(7, 4, B), s(7, 5, B), s(7, 6, B),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '活三：三枚连续棋子两端均空，下一步可发展为活四。',
        explanationEn: 'Open three: 3 stones with both ends open. Can become open four next move.',
      },
      {
        id: 'p205',
        descZh: '识别眠三：黑方有三枚连续棋子，一端被堵。点击确认。',
        descEn: 'Identify three: Black has 3 stones with one end blocked. Click.',
        setup: [
          s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, W),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '眠三：三枚连续棋子一端被堵，威胁较弱，只能从另一端发展。',
        explanationEn: 'Three: 3 stones with one end blocked. Weaker threat.',
      },
      {
        id: 'p206',
        descZh: '识别活二：黑方有两枚连续棋子，两端均空。点击确认。',
        descEn: 'Identify two: Black has 2 stones with both ends open. Click.',
        setup: [
          s(7, 5, B), s(7, 6, B),
        ],
        correctMoves: [pos(7, 5)],
        explanationZh: '活二：两枚连续棋子两端均空，是最基础的进攻雏形。',
        explanationEn: 'Two: 2 stones with both ends open. The most basic building block.',
      },
    ],
    contentZh: `
<h3>棋型是五子棋的语言</h3>
<p>高手看棋型，新手看棋子。棋型是评估局面的核心工具。</p>

<h3>五连（Five）</h3>
<p>5 枚或以上连续同色棋子，直接获胜。</p>

<h3>活四（Open Four）</h3>
<p>4 枚连续 + 两端均空。对手必须立即封堵一端，但只能堵一个方向。</p>

<h3>冲四（Four）</h3>
<p>4 枚连续 + 一端被堵。威胁次于活四。</p>

<h3>活三（Open Three）</h3>
<p>3 枚连续 + 两端均空。下一步可发展为活四。</p>

<h3>眠三（Three）</h3>
<p>3 枚连续 + 一端被堵。威胁较弱。</p>

<h3>活二（Two）</h3>
<p>2 枚连续 + 两端均空。进攻的起点。</p>
    `,
  },

  // ============================================================
  // 第 3 章：四三必胜
  // ============================================================
  {
    id: 'ch03',
    titleZh: '四三必胜',
    titleEn: 'Four-Three Victory',
    order: 3,
    puzzles: [
      {
        id: 'p301',
        descZh: '【四三必胜】黑方如何一步形成冲四+活三获胜？',
        descEn: '[Four-Three] How does Black win in one move with four + three?',
        setup: [
          s(7, 5, B), s(7, 6, B), s(7, 7, B),   // 横向活三
          s(6, 7, B), s(8, 7, B),                 // 纵向冲四雏形
          s(7, 9, W), s(6, 9, W),                 // 白方干扰
        ],
        correctMoves: [pos(7, 8)],
        explanationZh: '落在(H8)！横向形成冲四（四连一端白方堵），纵向形成活三（两端空），四三必胜！',
        explanationEn: 'Place at (H8)! Horizontal four + vertical open three = Four-Three victory!',
      },
      {
        id: 'p302',
        descZh: '【四三必胜】黑方如何利用斜线形成四三？',
        descEn: '[Four-Three] Use diagonal to form four-three.',
        setup: [
          s(7, 7, B), s(8, 8, B), s(9, 9, B),   // 斜线活三
          s(6, 8, B), s(8, 6, B),                 // 斜线冲四雏形
          s(5, 10, W), s(10, 5, W),
        ],
        correctMoves: [pos(10, 10)],
        explanationZh: '落在(J11)！斜线方向形成冲四，另一斜线形成活三，四三必胜！',
        explanationEn: 'Place at (J11)! Diagonal four + diagonal three = Four-Three victory!',
      },
      {
        id: 'p303',
        descZh: '【四三必胜】黑方如何创造四三？',
        descEn: '[Four-Three] Create a four-three fork.',
        setup: [
          s(6, 6, B), s(7, 7, B), s(8, 6, B),
          s(8, 8, B), s(5, 9, W), s(9, 5, W),
        ],
        correctMoves: [pos(7, 6)],
        explanationZh: '落在(G8)！同时形成横向冲四和纵向活三，四三必胜！',
        explanationEn: 'Place at (G8)! Simultaneous horizontal four and vertical three!',
      },
      {
        id: 'p304',
        descZh: '【防守四三】白方如何同时封堵黑方两个方向的威胁？',
        descEn: '[Defense] Block Black\'s two threats simultaneously.',
        setup: [
          s(6, 6, B), s(7, 7, B), s(8, 6, B),
          s(8, 8, B),
          s(5, 9, W), s(9, 5, W),
        ],
        correctMoves: [pos(7, 6)],
        playerStone: W,
        explanationZh: '落在(G8)！同时封堵黑方斜线和纵向的活三/冲四威胁，一步防两路！',
        explanationEn: 'Place at (G8)! Blocks both diagonal and vertical threats at once!',
      },
    ],
    contentZh: `
<h3>什么是四三？</h3>
<p>四三（Four-Three）是五子棋最基础也是最常用的必胜手段。同时形成一个"四"（冲四或活四）和一个"活三"，对手只能封堵其中一个，另一个必然发展为五连。</p>

<h3>四三的两种类型</h3>
<ul>
  <li><b>冲四 + 活三</b>：最常见的四三形态</li>
  <li><b>活四 + 活三</b>：更强的形态，活四本身几乎不可防守</li>
</ul>

<h3>为什么四三是必胜？</h3>
<p>对手只有一手棋，只能堵一个威胁。你形成了两个独立威胁，必然有一个能发展成五连。</p>

<h3>如何构建四三</h3>
<ol>
  <li>先构建一个活三，迫使对手防守</li>
  <li>同时在另一方向构建冲四</li>
  <li>两步之内形成四三必胜</li>
</ol>
    `,
  },

  // ============================================================
  // 第 4 章：禁手入门
  // ============================================================
  {
    id: 'ch04',
    titleZh: '禁手入门',
    titleEn: 'Forbidden Moves',
    order: 4,
    puzzles: [
      {
        id: 'p401',
        descZh: '【三三禁手】黑方哪里落子会触发三三禁手？',
        descEn: '[Double Three] Where triggers double-three forbidden?',
        setup: [
          s(7, 5, B), s(7, 6, B),               // 横向活三雏形
          s(6, 7, B), s(8, 7, B),               // 纵向活三雏形
          s(5, 9, W), s(9, 9, W),
        ],
        correctMoves: [pos(7, 7)],
        explanationZh: '落在(H8)会同时形成横向活三和纵向活三，触发三三禁手！黑方不能落此处。',
        explanationEn: 'Placing at (H8) creates two open threes = Double Three forbidden!',
      },
      {
        id: 'p402',
        descZh: '【四四禁手】黑方哪里落子会触发四四禁手？',
        descEn: '[Double Four] Where triggers double-four forbidden?',
        setup: [
          s(7, 5, B), s(7, 6, B), s(7, 7, B),  // 横向冲四雏形
          s(6, 7, B), s(8, 7, B),                // 纵向冲四雏形
          s(5, 9, W), s(9, 9, W),
        ],
        correctMoves: [pos(7, 8)],
        isForbiddenPuzzle: true,
        explanationZh: '落在(H8)会同时形成横向冲四和纵向冲四，触发四四禁手！黑方不能落此处。',
        explanationEn: 'Placing at (H8) creates two fours = Double Four forbidden!',
      },
      {
        id: 'p403',
        descZh: '【长连禁手】黑方哪里落子会触发长连禁手？',
        descEn: '[Overline] Where triggers overline forbidden?',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, B), s(7, 8, B),
          s(6, 3, W), s(6, 9, W),
        ],
        correctMoves: [pos(7, 2)],
        isForbiddenPuzzle: true,
        explanationZh: '落在(G3)形成横向 7 枚连续，触发长连禁手！黑方不能落此处。注意：六枚及以上即算长连。',
        explanationEn: 'Placing at (G3) creates 7 in a row = Overline forbidden!',
      },
      {
        id: 'p404',
        descZh: '【五连优先】黑方落子同时形成五连和禁手，算五连还是禁手？点击五连位置确认。',
        descEn: '[Five overrides] Place a stone that forms five AND forbidden. Which wins?',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B),
          s(6, 7, B), s(8, 7, B),
          s(5, 9, W),
        ],
        correctMoves: [pos(7, 7)],
        explanationZh: '虽然同时形成了三三禁手，但同时也形成了五连！五连优先于禁手，黑方获胜！',
        explanationEn: 'Even though it creates double-three, the five in a row overrides! Black wins!',
      },
    ],
    contentZh: `
<h3>为什么要有禁手</h3>
<p>五子棋黑方有先手优势，胜率明显高于白方。禁手规则限制了黑方的某些落子，使黑白双方更平衡。</p>

<h3>三种禁手</h3>
<ul>
  <li><b>三三禁手</b>：一步落子形成两个活三</li>
  <li><b>四四禁手</b>：一步落子形成两个四（冲四或活四）</li>
  <li><b>长连禁手</b>：一步形成六枚或以上的连续棋子</li>
</ul>

<h3>重要原则</h3>
<ul>
  <li>禁手<b>仅对黑方</b>有效，白方不受限制</li>
  <li>如果一步同时形成<b>五连和禁手</b>，五连优先，判胜</li>
  <li>禁手必须在落子前检测，落子后判禁手则撤销该步</li>
</ul>

<h3>为什么白方没有禁手</h3>
<p>白方是后手方，本身处于劣势，不需要额外限制。</p>
    `,
  },

  // ============================================================
  // 第 5 章：禁手下的四三必胜
  // ============================================================
  {
    id: 'ch05',
    titleZh: '禁手下的四三必胜',
    titleEn: 'Four-Three Under Forbidden Rules',
    order: 5,
    puzzles: [
      {
        id: 'p501',
        descZh: '【禁手下四三】黑方在避免三三禁手的前提下，如何形成四三？',
        descEn: '[Four-Three under Forbidden] Form four-three avoiding double-three.',
        setup: [
          s(7, 5, B), s(7, 6, B),               // 横向活三
          s(6, 7, B),                             // 纵向活三雏形
          s(7, 3, W), s(8, 5, W), s(8, 7, W),
        ],
        correctMoves: [pos(6, 6)],
        explanationZh: '落在(F7)！形成斜线冲四 + 横向活三，注意此时不是三三禁手（因为冲四不算活三），合法！',
        explanationEn: 'Place at (F7)! Diagonal four + horizontal three — not double-three because four ≠ three.',
      },
      {
        id: 'p502',
        descZh: '【禁手下四三】黑方需要两步构建禁手下的四三。第一步做什么？',
        descEn: '[Two-step Four-Three] First move to set up four-three under forbidden.',
        setup: [
          s(6, 6, B), s(7, 7, B),               // 斜线活二
          s(8, 5, W), s(9, 7, W),
        ],
        correctMoves: [pos(8, 8)],
        explanationZh: '第一步落在(I9)！构建斜线活三 + 横向活二雏形，为下一步四三做准备。注意不要形成双三。',
        explanationEn: 'First move at (I9)! Build diagonal three + horizontal two setup.',
      },
    ],
    contentZh: `
<h3>禁手下的进攻策略</h3>
<p>黑方在有禁手限制下，不能简单地形成双三或双四。核心策略是：</p>

<h3>策略一：四三必胜（合法）</h3>
<p>四三（一个四 + 一个三）<b>不是禁手</b>，是黑方最可靠的必胜手段。</p>

<h3>策略二：VCF 连续冲四</h3>
<p>连续冲四迫使对手防守，最终形成五连。冲四本身不是禁手。</p>

<h3>策略三：做棋</h3>
<p>先不直接威胁，而是构建潜在威胁结构，后续两步内形成必胜。</p>

<h3>常见误区</h3>
<ul>
  <li>❌ 以为双三=双四=必胜 → 对黑方是禁手！</li>
  <li>✅ 正确的必胜手段是四三或 VCF</li>
  <li>⚠️ 白方没有禁手，可以任意使用双三/双四</li>
</ul>
    `,
  },

  // ============================================================
  // 第 6 章：VCF 连续冲四
  // ============================================================
  {
    id: 'ch06',
    titleZh: 'VCF 连续冲四',
    titleEn: 'VCF — Victory by Continuous Fours',
    order: 6,
    puzzles: [
      {
        id: 'p601',
        descZh: '【VCF 基础】黑方连续冲四两步获胜。第一步冲四在哪里？',
        descEn: '[VCF Basic] First four in a two-move VCF sequence.',
        setup: [
          s(6, 5, B), s(7, 5, B), s(8, 5, B),   // 纵向冲四雏形
          s(6, 6, B), s(6, 7, B),                 // 横向冲四雏形
          s(5, 5, W), s(9, 6, W), s(8, 8, W),
        ],
        correctMoves: [pos(9, 5)],
        explanationZh: '第一步冲四落在(J6)！迫使白方防守，同时为下一步冲四做准备。',
        explanationEn: 'First four at (J6)! Forces White to defend while setting up next four.',
      },
      {
        id: 'p602',
        descZh: '【VCF 进阶】黑方连续冲四三步获胜。第一步冲四在哪里？',
        descEn: '[VCF Advanced] First four in a three-move VCF sequence.',
        setup: [
          s(5, 5, B), s(6, 5, B), s(7, 5, B),   // 纵向冲四
          s(5, 6, B), s(5, 7, B),                 // 横向冲四雏形
          s(4, 5, W), s(8, 6, W), s(7, 8, W), s(4, 8, W),
        ],
        correctMoves: [pos(8, 5)],
        explanationZh: '第一步冲四落在(I6)！开始连续冲四序列。',
        explanationEn: 'First four at (I6)! Start the VCF sequence.',
      },
    ],
    contentZh: `
<h3>什么是 VCF？</h3>
<p>VCF（Victory by Continuous Fours）是通过连续冲四迫使对手必须防守，最终在某一步形成五连的战术。</p>

<h3>VCF 原理</h3>
<ol>
  <li>你冲四 → 对手必须堵住五连</li>
  <li>你再冲四 → 对手必须再堵</li>
  <li>重复直到你的棋子形成五连</li>
</ol>
<p>因为冲四只有一端空，对手只有唯一防守点，无法兼顾其他方向。</p>

<h3>VCF 与四三的区别</h3>
<ul>
  <li><b>四三</b>：一步形成两个威胁，对手只能堵一个</li>
  <li><b>VCF</b>：多步连续冲四，每步只有一个威胁但对手必须防守</li>
</ul>

<h3>VCF 的优势</h3>
<ul>
  <li>不受禁手限制（冲四不是禁手）</li>
  <li>黑方白方均可使用</li>
  <li>可以绕过对手的防守布局</li>
</ul>
    `,
  },

  // ============================================================
  // 第 7 章：防守技巧
  // ============================================================
  {
    id: 'ch07',
    titleZh: '防守技巧',
    titleEn: 'Defensive Techniques',
    order: 7,
    puzzles: [
      {
        id: 'p701',
        descZh: '【紧急防守】白方如何阻止黑方五连？',
        descEn: '[Urgent Defense] Block Black\'s five in a row.',
        setup: [
          s(7, 3, B), s(7, 4, B), s(7, 5, B), s(7, 6, B),
          s(3, 7, W), s(9, 7, W),
        ],
        correctMoves: [pos(7, 7)],
        playerStone: W,
        explanationZh: '必须落在 (H8) 堵住黑方的冲四！这是唯一的防守点。',
        explanationEn: 'Must block at (H8)! The only defensive move against a four.',
      },
      {
        id: 'p702',
        descZh: '【防守活三】白方如何阻止黑方活三变活四？',
        descEn: '[Block Open Three] Stop Black\'s open three.',
        setup: [
          s(7, 4, B), s(7, 5, B), s(7, 6, B),
          s(3, 7, W), s(9, 7, W), s(5, 3, W),
        ],
        correctMoves: [pos(7, 3), pos(7, 7)],
        playerStone: W,
        explanationZh: '有两个防守点：堵住活三的一端 (G4) 或另一端 (H8)。选择一端即可。',
        explanationEn: 'Two options: block at either end of the open three.',
      },
      {
        id: 'p703',
        descZh: '【防守双三】白方如何防守黑方的双三威胁？',
        descEn: '[Block Double Three] Defend against double three.',
        setup: [
          s(6, 6, B), s(7, 7, B), s(8, 6, B),   // 斜线活三
          s(6, 8, B), s(8, 8, B),                 // 另一斜线活三雏形
          s(5, 9, W),
        ],
        correctMoves: [pos(7, 6), pos(7, 8)],
        playerStone: W,
        explanationZh: '黑方即将形成双三！必须堵住其中一个活三的关键点。白方可以选择 (G8) 或 (H8)。',
        explanationEn: 'Black is about to form double three! Block at (G8) or (H8).',
      },
      {
        id: 'p704',
        descZh: '【防守四三】白方如何防守黑方的四三威胁？',
        descEn: '[Block Four-Three] Defend against four-three fork.',
        setup: [
          s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, B),  // 横向冲四
          s(6, 7, B), s(8, 7, B),                             // 纵向活三
          s(5, 7, W),
        ],
        correctMoves: [pos(7, 3)],
        playerStone: W,
        explanationZh: '四三威胁中，优先堵冲四的一端！因为冲四只有一端空，堵住即化解。活三可以后续再处理。',
        explanationEn: 'Always block the four first! The three can be dealt with later.',
      },
    ],
    contentZh: `
<h3>防守优先级</h3>
<ol>
  <li><b>五连威胁</b>：立即堵住！这是最高优先级</li>
  <li><b>冲四威胁</b>：堵住唯一空端</li>
  <li><b>活四威胁</b>：非常危险，尽量提前破坏</li>
  <li><b>活三威胁</b>：堵一端即可</li>
  <li><b>眠三/活二</b>：可暂时不理</li>
</ol>

<h3>四三防守策略</h3>
<p>面对四三威胁：</p>
<ul>
  <li>优先堵冲四（唯一防守点）</li>
  <li>如果活三也是活四威胁，需要更复杂的防守</li>
</ul>

<h3>双三/双四防守</h3>
<ul>
  <li>黑方双三是禁手，白方可以利用规则</li>
  <li>白方双三/双四合法，黑方必须提前破坏</li>
</ul>

<h3>防守要诀</h3>
<ul>
  <li>进攻是最好的防守</li>
  <li>不要被动防守，要在防守中反击</li>
  <li>识别对手的做棋意图，提前破坏</li>
</ul>
    `,
  },

  // ============================================================
  // 第 8 章：做棋与全局策略
  // ============================================================
  {
    id: 'ch08',
    titleZh: '做棋与全局策略',
    titleEn: 'Setup & Global Strategy',
    order: 8,
    puzzles: [
      {
        id: 'p801',
        descZh: '【做棋】黑方如何构建一个潜在的必胜结构？',
        descEn: '[Setup] Build a potential winning structure.',
        setup: [
          s(7, 7, B),                               // 天元
          s(6, 6, W), s(8, 8, W),                   // 白方对角防守
        ],
        correctMoves: [pos(7, 6)],
        explanationZh: '落在 (G8)！构建斜线活二 + 横向活二，为后续做棋做准备。这是"两扇门"开局技巧。',
        explanationEn: 'Place at (G8)! Build diagonal + horizontal two\'s — a classic setup.',
      },
      {
        id: 'p802',
        descZh: '【弃子战术】黑方故意放弃一个局部，换取全局优势。点击弃子位置。',
        descEn: '[Sacrifice] Sacrifice a local position for global advantage.',
        setup: [
          s(6, 6, B), s(7, 7, B), s(8, 6, B),   // 斜线活三（黑）
          s(6, 8, B),                               // 另一方向
          s(5, 6, W), s(9, 6, W), s(7, 5, W), s(7, 9, W),
        ],
        correctMoves: [pos(8, 8)],
        explanationZh: '落在 (I9)！看似放弃斜线活三，但同时在另一方向构建更强的威胁。弃子取势！',
        explanationEn: 'Place at (I9)! Sacrifice the diagonal three to build a stronger threat elsewhere.',
      },
    ],
    contentZh: `
<h3>做棋（Setup）</h3>
<p>做棋是指在不直接威胁对手的情况下，构建潜在必胜结构。高手 vs 新手的核心区别。</p>

<h3>做棋三原则</h3>
<ol>
  <li><b>多重威胁</b>：构建多个潜在威胁方向</li>
  <li><b>隐蔽性</b>：让对手难以察觉你的真实意图</li>
  <li><b>效率</b>：每步棋都服务于最终目标</li>
</ol>

<h3>弃子战术</h3>
<p>故意放弃一个局部利益，换取全局优势或更隐蔽的进攻路线。</p>

<h3>全局策略</h3>
<ul>
  <li><b>开局</b>：控制中心（天元附近），保持平衡</li>
  <li><b>中盘</b>：构建威胁，同时破坏对手的结构</li>
  <li><b>收官</b>：将优势转化为胜势，精准计算</li>
</ul>
    `,
  },

  // ============================================================
  // 第 9 章：AI 对战实战
  // ============================================================
  {
    id: 'ch09',
    titleZh: 'AI 对战实战',
    titleEn: 'AI Battle Practice',
    order: 9,
    puzzles: [
      {
        id: 'p901',
        descZh: '【AI 对战】面对 AI 的冲四威胁，你如何防守？',
        descEn: '[AI Battle] Defend against AI\'s four.',
        setup: [
          s(7, 4, B), s(7, 5, B), s(7, 6, B), s(7, 7, B),  // AI 横向冲四
          s(3, 7, W), s(9, 7, W), s(5, 4, W),               // 你的棋子
          s(4, 5, B),                                         // AI 另一威胁
        ],
        correctMoves: [pos(7, 3)],
        playerStone: W,
        explanationZh: '先堵冲四 (G4)！AI 的冲四威胁最紧急。另一方向的威胁可以稍后处理。',
        explanationEn: 'Block the four first at (G4)! The four is the most urgent threat.',
      },
      {
        id: 'p902',
        descZh: '【AI 对战】AI 已经形成活三，你如何防守？',
        descEn: '[AI Battle] Block AI\'s open three.',
        setup: [
          s(6, 5, B), s(7, 5, B), s(8, 5, B),   // AI 纵向活三
          s(5, 5, W), s(9, 6, W), s(6, 7, W),
        ],
        correctMoves: [pos(9, 5), pos(6, 5)],
        playerStone: W,
        explanationZh: '堵住活三的一端即可。AI 的活三威胁中等优先级。',
        explanationEn: 'Block one end of the open three. Medium priority threat.',
      },
    ],
    contentZh: `
<h3>AI 的特点</h3>
<ul>
  <li>AI 擅长计算，不擅长策略</li>
  <li>AI 优先防守你的四/活三威胁</li>
  <li>AI 的进攻往往依赖 VCF 或四三</li>
</ul>

<h3>对战 AI 的策略</h3>
<ol>
  <li><b>开局</b>：占据天元附近，保持多方向发展</li>
  <li><b>中盘</b>：构建多重威胁，让 AI 忙于防守</li>
  <li><b>做棋</b>：AI 不擅长远距离规划，利用这一点</li>
  <li><b>防守</b>：优先处理 AI 的冲四威胁</li>
</ol>

<h3>难度对应策略</h3>
<ul>
  <li><b>简单</b>：AI 只搜索 2 层，容易被欺骗</li>
  <li><b>中等</b>：AI 搜索 3 层 + VCF，需要认真对待</li>
  <li><b>困难</b>：AI 搜索 4 层 + VCF，建议先防守再进攻</li>
</ul>
    `,
  },

  // ============================================================
  // 第 10 章：联机对战
  // ============================================================
  {
    id: 'ch10',
    titleZh: '联机对战',
    titleEn: 'Online PVP',
    order: 10,
    puzzles: [
      {
        id: 'p1001',
        descZh: '【联机基础】创建房间后，等待对手加入。点击"开始匹配"。',
        descEn: '[Online Basics] Create a room and wait for opponent.',
        setup: [],
        correctMoves: [pos(7, 7)],
        explanationZh: '创建房间后，系统会分配房间 ID，你可以分享给好友加入。',
        explanationEn: 'After creating a room, share the room ID with your friend.',
      },
      {
        id: 'p1002',
        descZh: '【联机对局】作为黑方先手，开局最佳位置是？',
        descEn: '[Online Match] Best opening move as Black.',
        setup: [],
        correctMoves: [pos(7, 7)],
        explanationZh: '天元是最经典的开局位置，控制中心，便于向四周发展。',
        explanationEn: 'Tengen is the classic opening, controlling the center.',
      },
    ],
    contentZh: `
<h3>联机对战流程</h3>
<ol>
  <li>创建房间（PVP 模式）</li>
  <li>分享房间 ID 给好友</li>
  <li>好友输入房间 ID 加入</li>
  <li>双方到齐后游戏自动开始</li>
  <li>黑方先手，轮流落子</li>
  <li>获胜/平局/投降后游戏结束</li>
</ol>

<h3>联机功能</h3>
<ul>
  <li>实时落子同步（WebSocket）</li>
  <li>悔棋（需对方同意）</li>
  <li>聊天</li>
  <li>棋谱保存与复盘</li>
  <li>禁手自动检测</li>
</ul>

<h3>联机礼仪</h3>
<ul>
  <li>不要长考（合理思考时间）</li>
  <li>悔棋前先询问对手</li>
  <li>尊重对手，友好交流</li>
</ul>

<h3>进阶建议</h3>
<ul>
  <li>完成全部 10 章学习后再联机对战</li>
  <li>先和 AI 对战熟练后再挑战真人</li>
  <li>复盘分析是提高的关键</li>
</ul>
    `,
  },
];

/// 导出默认
export default LEARNING_DATA;
