const STONE = { EMPTY: 0, BLACK: 1, WHITE: 2 };

const Board = {
  SIZE: 15,
  create() { return Array.from({ length: 15 }, () => new Array(15).fill(0)); },
  clone(board) { return board.map(row => row.slice()); },
  get(board, r, c) { return board[r][c]; },
  set(board, r, c, stone) { const newBoard = Board.clone(board); newBoard[r][c] = stone; return newBoard; },
  isEmpty(board, r, c) { return board[r][c] === 0; },
  isFull(board) { return board.every(row => row.every(cell => cell !== 0)); },
  isInBounds(r, c) { return r >= 0 && r < 15 && c >= 0 && c < 15; },
};

const BOARD_SIZE = Board.SIZE;

module.exports = { Board, STONE, BOARD_SIZE };
