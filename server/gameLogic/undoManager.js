'use strict';

const UndoManager = {
  // 创建空栈
  create() {
    return { stack: [] };
  },

  // 压入快照，返回新 UndoManager 状态
  push(um, snapshot) {
    return { stack: [...um.stack, snapshot] };
  },

  // 弹出栈顶，返回 { manager, snapshot } 或 null（栈空时）
  pop(um) {
    if (um.stack.length === 0) return null;
    const stack = um.stack.slice(0, -1);
    const snapshot = um.stack[um.stack.length - 1];
    return { manager: { stack }, snapshot };
  },

  // 查看栈顶（不弹出），栈空返回 null
  peek(um) {
    if (um.stack.length === 0) return null;
    return um.stack[um.stack.length - 1];
  },

  isEmpty(um) {
    return um.stack.length === 0;
  },

  clear(um) {
    return { stack: [] };
  },

  size(um) {
    return um.stack.length;
  },
};

module.exports = { UndoManager };
