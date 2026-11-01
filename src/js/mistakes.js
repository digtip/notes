/**
 * 错题本视图：筛选、增删改查、重练自评、转复习卡、问 AI
 */
(function () {
  const SM = window.SM;
  const REASONS = ['概念不清', '方法不会', '粗心失误', '审题错误', '其他'];

  // ---------- 筛选条 ----------
  function renderSubjectChips() {
    const box = SM.$('#mistake-subject-chips');
    const items = [''].concat(SM.state.subjects);
    box.innerHTML = items
      .map(
        (s) =>
          `<button class="chip ${SM.state.mistakeFilter.subject === s ? 'active' : ''}" data-subject="${SM.esc(s)}">
             ${s === '' ? '全部' : SM.esc(s)}
           </button>`
      )
      .join('');
    SM.$$('button', box).forEach((chip) => {
      chip.addEventListener('click', () => {
        SM.state.mistakeFilter.subject = chip.dataset.subject;
        renderSubjectChips();
        renderList();
      });
    });
  }

  function bindFilters() {
    SM.$('#mistake-mastery').addEventListener('change', (e) => {
      SM.state.mistakeFilter.mastery = e.target.value;
      renderList();
    });
    let searchTimer = null;
    SM.$('#mistake-search').addEventListener('input', (e) => {
      clearTimeout(searchTimer);
      searchTimer = setTimeout(() => {
        SM.state.mistakeFilter.keyword = e.target.value.trim();
        renderList();
      }, 240);
    });
    SM.$('#btn-add-mistake').addEventListener('click', () => openMistakeModal(null));
  }

  // ---------- 列表 ----------
  async function renderList() {
    const f = SM.state.mistakeFilter;
    const list = await SM.invoke('list_mistakes', {
      subject: f.subject || null,
      mastery: f.mastery || null,
      keyword: f.keyword || null,
    });
    const box = SM.$('#mistake-list');
    if (list.length === 0) {
      box.innerHTML = `<div class="empty">还没有错题记录 —— 做错题不丢人，把它收进来搞定它！💪</div>`;
      return;
    }
    box.innerHTML = list.map(renderCard).join('');
    SM.$$('.mistake-card', box).forEach((el) => bindCardActions(el));
  }

  function renderCard(m) {
    const answers = [];
    if (m.myAnswer) answers.push(`<div><b>我的答案：</b><span class="wrong">${SM.esc(m.myAnswer)}</span></div>`);
    if (m.correctAnswer) answers.push(`<div><b>正确答案：</b>${SM.esc(m.correctAnswer)}</div>`);
    return `<div class="mistake-card mastery-${m.mastery}" data-id="${m.id}">
      <div class="mistake-top">
        <div style="display:flex;gap:8px;align-items:center">
          <span class="subject-badge">${SM.esc(m.subject)}</span>
          <span class="mastery-badge ${m.mastery}">${m.mastery}</span>
        </div>
        <span class="muted">错 ${m.wrongCount} 次 · 对 ${m.reviewCount} 次</span>
      </div>
      <div class="mistake-q clamp" data-act="expand">${SM.esc(m.question)}</div>
      ${answers.length ? `<div class="mistake-answers">${answers.join('')}</div>` : ''}
      <div class="mistake-meta">
        ${m.tags ? `<span class="meta-tag">🏷 ${SM.esc(m.tags)}</span>` : ''}
        ${m.source ? `<span class="meta-tag">📄 ${SM.esc(m.source)}</span>` : ''}
        ${m.reason ? `<span class="meta-tag">💡 ${SM.esc(m.reason)}</span>` : ''}
        ${m.nextReview ? `<span class="meta-tag">下次复习 ${SM.esc(m.nextReview.slice(5))}</span>` : ''}
      </div>
      <div class="mistake-actions">
        <button class="btn green small" data-act="right">✓ 重练对了</button>
        <button class="btn danger small" data-act="wrong">✗ 又错了</button>
        <button class="btn ghost small" data-act="tocard">🔄 转复习卡</button>
        <button class="btn ghost small" data-act="askai">💡 问 AI</button>
        <span class="spacer"></span>
        <button class="btn ghost small" data-act="edit">编辑</button>
        <button class="btn ghost small" data-act="del">删除</button>
      </div>
    </div>`;
  }

  function bindCardActions(el) {
    const id = Number(el.dataset.id);
    const q = SM.$('.mistake-q', el);

    q.addEventListener('click', () => q.classList.toggle('clamp'));

    const act = (name, fn) =>
      SM.$$(`[data-act="${name}"]`, el).forEach((b) => b.addEventListener('click', fn));

    act('right', async () => {
      const m = await SM.invoke('practice_mistake', { id, correct: true });
      SM.toast(m.mastery === '已掌握' ? '🎉 已掌握！这道题拿下啦' : `很好！下次 ${m.nextReview.slice(5)} 再巩固一次`, 'success');
      renderList();
    });

    act('wrong', async () => {
      const m = await SM.invoke('practice_mistake', { id, correct: false });
      SM.toast(`没关系，明天 ${m.nextReview.slice(5)} 再来一次`, 'warning');
      renderList();
    });

    act('tocard', async () => {
      await SM.invoke('mistake_to_card', { id });
      SM.toast('已加入「错题卡」牌组，会按遗忘曲线安排复习', 'success');
    });

    act('askai', () => {
      SM.state.aiPendingQuestion = q.textContent;
      SM.switchView('ai');
    });

    act('edit', () => openMistakeModal(id));

    act('del', async () => {
      if (await SM.confirm('删除错题', '删除后无法恢复，确定要删除这道错题吗？')) {
        await SM.invoke('delete_mistake', { id });
        SM.toast('已删除', 'success');
        renderList();
      }
    });
  }

  // ---------- 添加 / 编辑弹窗 ----------
  function openMistakeModal(editId) {
    const isEdit = editId != null;
    let data = { subject: '数学', question: '', myAnswer: '', correctAnswer: '', tags: '', source: '', reason: REASONS[0] };
    if (isEdit) {
      const card = SM.$(`#mistake-list .mistake-card[data-id="${editId}"]`);
      data.subject = SM.$('.subject-badge', card).textContent;
      data.question = SM.$('.mistake-q', card).textContent;
      const ans = SM.$$('.mistake-answers div', card);
      ans.forEach((a) => {
        const label = a.textContent.slice(0, 5);
        if (label.startsWith('我的答案')) data.myAnswer = a.textContent.replace('我的答案：', '').trim();
        if (label.startsWith('正确答案')) data.correctAnswer = a.textContent.replace('正确答案：', '').trim();
      });
      const tags = SM.$$('.meta-tag', card);
      tags.forEach((t) => {
        const txt = t.textContent;
        if (txt.startsWith('🏷')) data.tags = txt.slice(2).trim();
        if (txt.startsWith('📄')) data.source = txt.slice(2).trim();
        if (txt.startsWith('💡')) data.reason = txt.slice(2).trim();
      });
    }

    const modal = SM.openModal(`
      <h2>${isEdit ? '编辑错题' : '添加错题'}</h2>
      <div class="form-row">
        <label>学科</label>
        <select id="mk-subject" class="select">${SM.state.subjects
          .map((s) => `<option ${s === data.subject ? 'selected' : ''}>${SM.esc(s)}</option>`)
          .join('')}</select>
      </div>
      <div class="form-row">
        <label>题目内容 *</label>
        <textarea id="mk-question" class="input" placeholder="把题目抄进来（可以只写关键条件）">${SM.esc(data.question)}</textarea>
      </div>
      <div class="form-row row-2">
        <div>
          <label>我当时的答案（可选）</label>
          <input id="mk-my" class="input" value="${SM.esc(data.myAnswer)}">
        </div>
        <div>
          <label>正确答案（可选）</label>
          <input id="mk-correct" class="input" value="${SM.esc(data.correctAnswer)}">
        </div>
      </div>
      <div class="form-row row-2">
        <div>
          <label>知识标签（可选，用空格分隔）</label>
          <input id="mk-tags" class="input" value="${SM.esc(data.tags)}" placeholder="例：一元一次方程 移项">
        </div>
        <div>
          <label>出处（可选）</label>
          <input id="mk-source" class="input" value="${SM.esc(data.source)}" placeholder="例：期中卷 / 课时练 P23">
        </div>
      </div>
      <div class="form-row">
        <label>错因</label>
        <select id="mk-reason" class="select">${REASONS.map(
          (r) => `<option ${r === data.reason ? 'selected' : ''}>${r}</option>`
        ).join('')}</select>
      </div>
      <div class="modal-actions">
        <button class="btn ghost" id="mk-cancel">取消</button>
        <button class="btn primary" id="mk-save">保存</button>
      </div>`);

    SM.$('#mk-cancel', modal).addEventListener('click', () => SM.closeModal());
    SM.$('#mk-save', modal).addEventListener('click', async () => {
      const input = {
        subject: SM.$('#mk-subject', modal).value,
        question: SM.$('#mk-question', modal).value,
        myAnswer: SM.$('#mk-my', modal).value,
        correctAnswer: SM.$('#mk-correct', modal).value,
        tags: SM.$('#mk-tags', modal).value,
        source: SM.$('#mk-source', modal).value,
        reason: SM.$('#mk-reason', modal).value,
      };
      if (!input.question.trim()) {
        SM.toast('题目内容不能为空', 'warning');
        return;
      }
      try {
        if (isEdit) {
          await SM.invoke('update_mistake', { id: editId, input });
        } else {
          await SM.invoke('add_mistake', { input });
        }
        SM.closeModal();
        SM.toast(isEdit ? '已保存修改' : '错题已收进本子，明天见！', 'success');
        renderList();
      } catch (e) {
        SM.toast('保存失败：' + e, 'error');
      }
    });
  }

  // ---------- 注册视图 ----------
  SM.views.mistakes = {
    show() {
      renderSubjectChips();
      renderList();
    },
    init() {
      bindFilters();
    },
  };

  document.addEventListener('DOMContentLoaded', () => SM.views.mistakes.init());
})();
