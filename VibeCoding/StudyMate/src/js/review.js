/**
 * 复习视图：牌组选择、卡片播放器（翻面自评）、卡片库管理
 */
(function () {
  const SM = window.SM;
  const DECKS = ['全部', '英语词汇', '古诗文', '知识点', '错题卡'];

  let queue = []; // 本次待复习队列
  let index = 0; // 当前位置
  let revealed = false; // 是否已显示答案
  let session = { done: 0, forget: 0, fuzzy: 0, good: 0 }; // 本次战绩

  // ---------- 牌组 tabs ----------
  function renderDeckTabs() {
    const box = SM.$('#deck-tabs');
    box.innerHTML = DECKS.map(
      (d) =>
        `<button class="chip ${SM.state.reviewDeck === d ? 'active' : ''}" data-deck="${SM.esc(d)}">${SM.esc(d)}</button>`
    ).join('');
    SM.$$('button', box).forEach((chip) => {
      chip.addEventListener('click', async () => {
        SM.state.reviewDeck = chip.dataset.deck;
        renderDeckTabs();
        await loadQueue();
      });
    });
  }

  // ---------- 加载队列 ----------
  async function loadQueue() {
    const decks = SM.state.reviewDeck === '全部' ? null : [SM.state.reviewDeck];
    try {
      queue = await SM.invoke('due_cards', { decks, newLimit: 10 });
    } catch (e) {
      queue = [];
      SM.toast('加载卡片失败：' + e, 'error');
    }
    index = 0;
    revealed = false;
    session = { done: 0, forget: 0, fuzzy: 0, good: 0 };
    renderPlayer();
  }

  // ---------- 渲染播放器 ----------
  function renderPlayer() {
    const box = SM.$('#review-player');
    const total = queue.length;

    if (total === 0) {
      box.innerHTML = `<div class="review-done">
        <div class="big">🎉</div>
        <div class="msg">${todayAllDoneText()}</div>
        <div class="muted">已经复习 ${session.done} 张 · 想多练可以点开下面的「管理卡片库」</div>
      </div>`;
      renderFoot();
      return;
    }

    const card = queue[index];
    const progress = Math.round((index / total) * 100);
    box.innerHTML = `
      <div class="review-progress">
        <span>${index + 1} / ${total}</span>
        <div class="progress-track"><div class="progress-fill" style="width:${progress}%"></div></div>
        <span>${SM.esc(card.deck)}</span>
      </div>
      <div class="review-card-face">
        <div class="review-front">${SM.esc(card.front)}</div>
        ${card.extra ? `<div class="review-deck">${SM.esc(card.extra)}</div>` : ''}
        ${
          revealed
            ? `<div class="review-back">${SM.esc(card.back)}</div>
               <div class="review-actions">
                 <button class="rate-btn rate-forget" data-q="0">😵 忘记<span style="display:block;font-size:11px;font-weight:400">明天再来</span></button>
                 <button class="rate-btn rate-fuzzy" data-q="1">🤔 模糊<span style="display:block;font-size:11px;font-weight:400">缩短间隔</span></button>
                 <button class="rate-btn rate-good" data-q="2">🙂 认识<span style="display:block;font-size:11px;font-weight:400">拉长间隔</span></button>
               </div>`
            : `<div class="review-actions"><button class="btn primary" id="btn-reveal" style="font-size:16px;padding:12px 34px">看答案</button></div>`
        }
      </div>`;

    if (revealed) {
      SM.$$('.rate-btn', box).forEach((btn) => btn.addEventListener('click', () => rate(Number(btn.dataset.q))));
    } else {
      SM.$('#btn-reveal', box).addEventListener('click', () => {
        revealed = true;
        renderPlayer();
      });
    }
    renderFoot();
  }

  function todayAllDoneText() {
    const deck = SM.state.reviewDeck;
    return deck === '全部'
      ? '今日复习完成！这些卡片都记住啦'
      : `「${deck}」今天没有待复习的卡片了`;
  }

  function renderFoot() {
    const foot = SM.$('#review-foot');
    const chips = [];
    chips.push(`本次已复习 ${session.done} 张`);
    if (session.good) chips.push(`认识 ${session.good}`);
    if (session.fuzzy) chips.push(`模糊 ${session.fuzzy}`);
    if (session.forget) chips.push(`忘记 ${session.forget}`);
    chips.push(`记得牢的间隔会越来越长 🌱`);
    foot.innerHTML = chips.map((c) => `<span>${SM.esc(c)}</span>`).join('<span>·</span>');
  }

  // ---------- 自评 ----------
  async function rate(quality) {
    const card = queue[index];
    try {
      await SM.invoke('review_card', { id: card.id, quality });
    } catch (e) {
      SM.toast('保存复习结果失败：' + e, 'error');
    }
    session.done++;
    if (quality === 0) session.forget++;
    else if (quality === 1) session.fuzzy++;
    else session.good++;

    index++;
    revealed = false;
    if (index >= queue.length) {
      queue = [];
      index = 0;
    }
    renderPlayer();
  }

  // ---------- 卡片库管理 ----------
  async function renderManage() {
    const stats = await SM.invoke('card_stats');
    SM.$('#card-stats-text').textContent =
      `共 ${stats.total} 张卡片 · 今日到期 ${stats.dueToday} 张 · 今日已复习 ${stats.reviewedToday} 张`;
    const cards = await SM.invoke('list_cards', {});
    const box = SM.$('#card-manage-list');
    if (cards.length === 0) {
      box.innerHTML = `<div class="empty">卡片库是空的</div>`;
      return;
    }
    box.innerHTML = cards
      .slice(0, 500)
      .map(
        (c) => `<div class="manage-row" data-id="${c.id}">
          <span class="deck">${SM.esc(c.deck)}</span>
          <span class="front" title="${SM.esc(c.front)}">${SM.esc(c.front)}</span>
          <span class="state">${c.suspended ? '已暂停' : c.intervalDays > 0 ? `间隔 ${c.intervalDays} 天` : '新卡'}</span>
          <button class="btn ghost small" data-act="toggle">${c.suspended ? '恢复' : '暂停'}</button>
          ${c.origin !== 'builtin' ? '<button class="btn ghost small" data-act="del">删除</button>' : ''}
        </div>`
      )
      .join('');
    SM.$$('.manage-row', box).forEach((row) => {
      const id = Number(row.dataset.id);
      const suspended = SM.$('.state', row).textContent === '已暂停';
      const toggleBtn = SM.$('[data-act="toggle"]', row);
      if (toggleBtn)
        toggleBtn.addEventListener('click', async () => {
          await SM.invoke('toggle_card_suspend', { id, suspended: !suspended });
          renderManage();
        });
      const delBtn = SM.$('[data-act="del"]', row);
      if (delBtn)
        delBtn.addEventListener('click', async () => {
          if (await SM.confirm('删除卡片', '删除后无法恢复，确定吗？')) {
            try {
              await SM.invoke('delete_card', { id });
              SM.toast('已删除', 'success');
              renderManage();
            } catch (e) {
              SM.toast(String(e), 'warning');
            }
          }
        });
    });
  }

  function openAddCardModal() {
    const modal = SM.openModal(`
      <h2>添加自定义卡片</h2>
      <div class="form-row">
        <label>牌组</label>
        <select id="card-deck" class="select">
          <option>知识点</option><option>英语词汇</option><option>古诗文</option><option>错题卡</option>
        </select>
      </div>
      <div class="form-row">
        <label>正面（提示 / 问题）*</label>
        <textarea id="card-front" class="input" placeholder="例：光在水中的传播速度大约是多少？"></textarea>
      </div>
      <div class="form-row">
        <label>背面（答案 / 内容）*</label>
        <textarea id="card-back" class="input" placeholder="例：约为真空中的 3/4，约 2.25×10⁸ m/s"></textarea>
      </div>
      <div class="modal-actions">
        <button class="btn ghost" id="card-cancel">取消</button>
        <button class="btn primary" id="card-save">保存</button>
      </div>`);
    SM.$('#card-cancel', modal).addEventListener('click', () => SM.closeModal());
    SM.$('#card-save', modal).addEventListener('click', async () => {
      const input = {
        deck: SM.$('#card-deck', modal).value,
        front: SM.$('#card-front', modal).value,
        back: SM.$('#card-back', modal).value,
        extra: '',
      };
      if (!input.front.trim() || !input.back.trim()) {
        SM.toast('正面和背面都要填哦', 'warning');
        return;
      }
      try {
        await SM.invoke('add_card', { input });
        SM.closeModal();
        SM.toast('卡片已加入牌组', 'success');
        loadQueue();
      } catch (e) {
        SM.toast(String(e), 'warning');
      }
    });
  }

  // ---------- 注册视图 ----------
  SM.views.review = {
    async show() {
      renderDeckTabs();
      await loadQueue();
      renderManage();
    },
    init() {
      SM.$('#btn-add-card').addEventListener('click', openAddCardModal);
      SM.$('#btn-reseed').addEventListener('click', async () => {
        const n = await SM.invoke('reseed_builtin');
        SM.toast(n > 0 ? `已恢复 ${n} 张内置卡片` : '内置卡片都在，没有缺失', 'success');
        renderManage();
        loadQueue();
      });
    },
  };

  document.addEventListener('DOMContentLoaded', () => SM.views.review.init());
})();
