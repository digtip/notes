/**
 * 学伴 StudyMate —— 前端核心（工具、路由、弹窗、Toast、Mock）
 */
(function () {
  const SM = (window.SM = {
    state: {
      view: 'today',
      subjects: ['语文', '数学', '英语', '物理', '化学', '生物', '历史', '地理', '道法'],
      mistakeFilter: { subject: '', mastery: '', keyword: '' },
      reviewDeck: '全部',
      refCategory: 'math',
      aiPendingQuestion: null,
    },
    views: {},
  });

  // ---------- 基础工具 ----------
  SM.$ = (sel, root) => (root || document).querySelector(sel);
  SM.$$ = (sel, root) => Array.from((root || document).querySelectorAll(sel));

  SM.esc = (s) =>
    String(s == null ? '' : s)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');

  SM.fmtDate = (d) => {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  };

  SM.todayStr = () => SM.fmtDate(new Date());

  SM.fmtDateTime = () => {
    const d = new Date();
    return (
      `${d.getFullYear()}年${d.getMonth() + 1}月${d.getDate()}日 ` +
      `星期${['日', '一', '二', '三', '四', '五', '六'][d.getDay()]}`
    );
  };

  // ---------- Tauri 调用（无 Tauri 环境时走 Mock，便于浏览器预览） ----------
  SM.invoke = (cmd, args = {}) => {
    if (window.__TAURI__ && window.__TAURI__.core) {
      return window.__TAURI__.core.invoke(cmd, args);
    }
    return Promise.resolve(mockData(cmd, args));
  };

  SM.hasTauri = () => !!(window.__TAURI__ && window.__TAURI__.core);

  // ---------- Toast ----------
  SM.toast = (msg, type = 'info', ms = 2400) => {
    const root = SM.$('#toast-root');
    const el = document.createElement('div');
    el.className = `toast ${type}`;
    el.textContent = msg;
    root.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transition = 'opacity 0.3s';
      setTimeout(() => el.remove(), 320);
    }, ms);
  };

  // ---------- 弹窗 ----------
  SM.openModal = (html) => {
    const root = SM.$('#modal-root');
    root.innerHTML = `<div class="modal-mask"><div class="modal">${html}</div></div>`;
    const mask = SM.$('.modal-mask', root);
    mask.addEventListener('mousedown', (e) => {
      if (e.target === mask) SM.closeModal();
    });
    return SM.$('.modal', root);
  };

  SM.closeModal = () => {
    SM.$('#modal-root').innerHTML = '';
  };

  /** 确认对话框，返回 Promise<boolean> */
  SM.confirm = (title, text, dangerText = '确认') =>
    new Promise((resolve) => {
      const modal = SM.openModal(`
        <h2>${SM.esc(title)}</h2>
        <p class="confirm-body">${SM.esc(text)}</p>
        <div class="modal-actions">
          <button class="btn ghost" data-act="no">取消</button>
          <button class="btn danger" data-act="yes">${SM.esc(dangerText)}</button>
        </div>`);
      SM.$('[data-act="no"]', modal).addEventListener('click', () => {
        SM.closeModal();
        resolve(false);
      });
      SM.$('[data-act="yes"]', modal).addEventListener('click', () => {
        SM.closeModal();
        resolve(true);
      });
    });

  // ---------- 视图切换 ----------
  SM.switchView = (name) => {
    SM.state.view = name;
    SM.$$('.nav-item').forEach((b) => b.classList.toggle('active', b.dataset.view === name));
    SM.$$('.view').forEach((v) => v.classList.toggle('active', v.id === `view-${name}`));
    const view = SM.views[name];
    if (view && typeof view.show === 'function') {
      Promise.resolve(view.show()).catch((e) => {
        console.error('视图加载失败:', e);
        SM.toast('页面加载失败：' + (e && e.message ? e.message : e), 'error');
      });
    }
  };

  // ---------- 学科下拉选项 ----------
  SM.subjectOptions = (withAll) => {
    const list = withAll ? [''].concat(SM.state.subjects) : SM.state.subjects;
    return list
      .map((s) => `<option value="${SM.esc(s)}">${s === '' ? '不选学科' : SM.esc(s)}</option>`)
      .join('');
  };

  // ---------- Mock 数据（仅浏览器预览用） ----------
  function mockData(cmd, args) {
    const today = SM.todayStr();
    const samplePoems = [
      { id: 1, deck: '古诗文', front: '《观沧海》 · 曹操（东汉）', back: '东临碣石，以观沧海。\n水何澹澹，山岛竦峙。', extra: '常考默写篇目', origin: 'builtin', ease: 2.5, intervalDays: 0, reps: 0, dueDate: today, suspended: false },
      { id: 2, deck: '古诗文', front: '《望岳》 · 杜甫（唐）', back: '岱宗夫如何？齐鲁青未了。', extra: '常考默写篇目', origin: 'builtin', ease: 2.5, intervalDays: 0, reps: 0, dueDate: today, suspended: false },
    ];
    const sampleCards = [
      { id: 11, deck: '英语词汇', front: 'achieve', back: 'v. 实现，达到（目标）', extra: '初中高频词', origin: 'builtin', ease: 2.5, intervalDays: 0, reps: 0, dueDate: today, suspended: false },
      { id: 12, deck: '知识点', front: '勾股定理的内容？', back: '直角三角形中，两条直角边为 a、b，斜边为 c，则 a² + b² = c²。', extra: '数学', origin: 'builtin', ease: 2.5, intervalDays: 0, reps: 0, dueDate: today, suspended: false },
    ];
    switch (cmd) {
      case 'get_dashboard':
        return {
          date: today, weekday: '三', streak: 3, dueCards: 12, reviewedToday: 4,
          tasksTotal: 3, tasksDone: 1, focusMinutesToday: 50,
          totalMistakes: 6, unsolvedMistakes: 4,
          weekLabels: ['周一', '周二', '周三', '周四', '周五', '周六', '周日'],
          weekFocus: [25, 0, 50, 15, 0, 75, 0],
        };
      case 'list_tasks':
        return [
          { id: 1, date: today, title: '数学卷子第 3 页', subject: '数学', estMinutes: 30, done: true, doneAt: '', pomodoros: 1 },
          { id: 2, date: today, title: '背英语 Unit 5 单词', subject: '英语', estMinutes: 20, done: false, doneAt: '', pomodoros: 0 },
        ];
      case 'list_open_tasks':
        return [
          { id: 2, date: today, title: '背英语 Unit 5 单词', subject: '英语', estMinutes: 20, done: false, doneAt: '', pomodoros: 0 },
        ];
      case 'list_mistakes':
        return [
          { id: 1, subject: '数学', question: '解方程：3(x − 2) = x + 4，并检验。', myAnswer: 'x = 1', correctAnswer: 'x = 5', tags: '一元一次方程', source: '期中卷', reason: '移项没变号', mastery: '未掌握', reviewCount: 0, wrongCount: 2, nextReview: today, createdAt: '', updatedAt: '' },
          { id: 2, subject: '英语', question: 'I ___ (be) to Beijing twice. 用所给词的正确形式填空', myAnswer: 'am', correctAnswer: 'have been（现在完成时）', tags: '现在完成时', source: '课时练', reason: '概念不清', mastery: '巩固中', reviewCount: 1, wrongCount: 1, nextReview: today, createdAt: '', updatedAt: '' },
        ];
      case 'due_cards':
        return args.decks && args.decks[0] === '古诗文' ? samplePoems : sampleCards.concat(samplePoems);
      case 'list_cards':
        return args.deck === '古诗文' ? samplePoems : sampleCards;
      case 'card_stats':
        return { total: 200, dueToday: 12, reviewedToday: 4, byDeck: [{ deck: '古诗文', total: 27 }, { deck: '英语词汇', total: 145 }, { deck: '知识点', total: 41 }] };
      case 'get_ai_config':
        return { baseUrl: '', model: '', mode: 'guide', keySet: false };
      case 'ai_chat':
        return '这道题考查的是【一元一次方程的解法】。\n你可以先想一想：方程两边能不能先把括号展开？\n展开后 3x − 6 = x + 4，接下来把含有 x 的项挪到一边试试看？\n（引导模式示例回复，在应用内为 AI 真实回答）';
      default:
        return null;
    }
  }

  // ---------- 启动 ----------
  document.addEventListener('DOMContentLoaded', () => {
    SM.$$('#nav .nav-item').forEach((btn) => {
      btn.addEventListener('click', () => SM.switchView(btn.dataset.view));
    });
    // 学科下拉填充
    SM.$('#task-subject').innerHTML = SM.subjectOptions(false);
    SM.$('#ai-subject').innerHTML = SM.subjectOptions(false);
    if (!SM.hasTauri()) {
      console.warn('[学伴] 浏览器预览模式：使用模拟数据，实际功能请在桌面应用中运行');
    }
    SM.switchView('today');
  });
})();
