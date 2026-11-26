/**
 * 今日视图：数据面板 + 今日任务 + 番茄钟 + 本周专注图表
 */
(function () {
  const SM = window.SM;

  // ---------- 番茄钟状态 ----------
  const pomo = {
    running: false,
    totalSec: 25 * 60,
    remainSec: 25 * 60,
    endAt: 0,
    timerId: null,
    taskId: null,
  };

  // ---------- 数据面板 ----------
  async function renderDashboard() {
    const d = await SM.invoke('get_dashboard');
    SM.$('#today-date').textContent = SM.fmtDateTime();
    SM.$('#today-hello').textContent =
      d.tasksTotal === 0 && d.dueCards > 0
        ? '今天还没有安排任务，先去复习几张卡片吧'
        : '今天也要元气满满地学习呀！';
    const streakEl = SM.$('#streak-badge');
    streakEl.textContent = `🔥 连续学习 ${d.streak} 天`;

    const cards = [
      { num: d.dueCards, label: '待复习卡片', cls: d.dueCards > 0 ? 'warn' : '', go: 'review' },
      { num: `${d.tasksDone}/${d.tasksTotal}`, label: '今日任务完成', cls: d.tasksDone >= d.tasksTotal ? 'good' : '', go: null },
      { num: d.focusMinutesToday, label: '今日专注（分钟）', cls: d.focusMinutesToday > 0 ? 'good' : '', go: null },
      { num: d.unsolvedMistakes, label: '未掌握错题', cls: d.unsolvedMistakes > 0 ? 'warn' : 'good', go: 'mistakes' },
    ];
    SM.$('#stat-grid').innerHTML = cards
      .map(
        (c, i) =>
          `<button class="stat-card ${c.go ? 'clickable' : ''}" data-go="${c.go || ''}" data-i="${i}">
             <div class="num ${c.cls}">${c.num}</div>
             <div class="label">${SM.esc(c.label)}</div>
           </button>`
      )
      .join('');
    SM.$$('#stat-grid .stat-card').forEach((el) => {
      el.addEventListener('click', () => {
        if (el.dataset.go) SM.switchView(el.dataset.go);
      });
    });

    renderWeek(d);
  }

  function renderWeek(d) {
    const max = Math.max(...d.weekFocus.map((v) => Math.round(v)), 30);
    const todayIdx = new Date().getDay() === 0 ? 6 : new Date().getDay() - 1;
    SM.$('#week-chart').innerHTML = d.weekLabels
      .map((label, i) => {
        const v = Math.round(d.weekFocus[i] || 0);
        const isToday = i === todayIdx;
        const h = v > 0 ? Math.max(6, Math.round((v / max) * 110)) : 0;
        return `<div class="week-col">
            <span class="week-val">${v > 0 ? v : ''}</span>
            <div class="week-bar ${v === 0 ? 'zero' : ''} ${isToday ? 'today-bar' : ''}" style="height:${h}px"></div>
            <span class="week-label ${isToday ? 'today-label' : ''}">${SM.esc(label)}</span>
          </div>`;
      })
      .join('');
  }

  // ---------- 任务列表 ----------
  async function renderTasks() {
    const list = await SM.invoke('list_tasks', { date: SM.todayStr() });
    const box = SM.$('#task-list');
    if (list.length === 0) {
      box.innerHTML = `<div class="empty">今天还没有任务，从上面添加一个吧 ☀️</div>`;
    } else {
      box.innerHTML = list
        .map(
          (t) => `<div class="task-item ${t.done ? 'done' : ''}" data-id="${t.id}">
            <button class="task-check" data-act="toggle" title="完成 / 撤销">${t.done ? '✓' : ''}</button>
            <span class="task-title-text">${SM.esc(t.title)}</span>
            ${t.subject ? `<span class="task-subject">${SM.esc(t.subject)}</span>` : ''}
            ${t.pomodoros > 0 ? `<span class="task-pomo">🍅×${t.pomodoros}</span>` : ''}
            <button class="icon-btn" data-act="del" title="删除">✕</button>
          </div>`
        )
        .join('');
      SM.$$('.task-item', box).forEach((row) => {
        const id = Number(row.dataset.id);
        SM.$('[data-act="toggle"]', row).addEventListener('click', async () => {
          await SM.invoke('toggle_task', { id });
          refreshAll();
        });
        SM.$('[data-act="del"]', row).addEventListener('click', async () => {
          if (await SM.confirm('删除任务', '确定要删除这个任务吗？')) {
            await SM.invoke('delete_task', { id });
            refreshAll();
          }
        });
      });
    }
    // 番茄钟的任务选择器同步（今日 + 往日未完成，分组显示）
    const sel = SM.$('#focus-task');
    const prev = sel.value;
    const open = await SM.invoke('list_open_tasks', {});
    const today = SM.todayStr();
    const todayOpen = open.filter((t) => t.date === today);
    const pastOpen = open.filter((t) => t.date < today);
    const opt = (t) =>
      `<option value="${t.id}">${SM.esc(t.title)}${t.date < today ? '（' + t.date.slice(5) + '）' : ''}</option>`;
    sel.innerHTML =
      '<option value="">不关联任务</option>' +
      (todayOpen.length + pastOpen.length === 0
        ? '<option value="" disabled>（先在上方添加今日任务）</option>'
        : (todayOpen.length ? '<optgroup label="今日">' + todayOpen.map(opt).join('') + '</optgroup>' : '') +
          (pastOpen.length ? '<optgroup label="往日未完成">' + pastOpen.map(opt).join('') + '</optgroup>' : ''));
    if (prev && open.some((t) => String(t.id) === prev)) sel.value = prev;
  }

  function bindTaskForm() {
    SM.$('#task-form').addEventListener('submit', async (e) => {
      e.preventDefault();
      const title = SM.$('#task-title').value.trim();
      if (!title) return;
      await SM.invoke('add_task', {
        date: SM.todayStr(),
        title,
        subject: SM.$('#task-subject').value || null,
        estMinutes: Number(SM.$('#task-minutes').value),
      });
      SM.$('#task-title').value = '';
      SM.toast('任务已添加', 'success');
      refreshAll();
    });
  }

  // ---------- 番茄钟 ----------
  function bindPomodoro() {
    const durSel = SM.$('#focus-duration');
    const timerEl = SM.$('#focus-timer');
    const startBtn = SM.$('#focus-start');
    const tip = SM.$('#focus-tip');

    durSel.addEventListener('change', () => {
      if (!pomo.running) {
        pomo.totalSec = Number(durSel.value) * 60;
        pomo.remainSec = pomo.totalSec;
        renderTime();
      }
    });

    startBtn.addEventListener('click', async () => {
      if (pomo.running) {
        // 暂停
        clearInterval(pomo.timerId);
        pomo.remainSec = Math.max(1, Math.round((pomo.endAt - Date.now()) / 1000));
        pomo.running = false;
        startBtn.textContent = '继续专注';
        timerEl.classList.remove('running');
        tip.textContent = '已暂停，随时继续 💪';
        return;
      }
      if (pomo.remainSec <= 0) {
        pomo.totalSec = Number(durSel.value) * 60;
        pomo.remainSec = pomo.totalSec;
      }
      pomo.running = true;
      pomo.endAt = Date.now() + pomo.remainSec * 1000;
      pomo.taskId = SM.$('#focus-task').value ? Number(SM.$('#focus-task').value) : null;
      startBtn.textContent = '暂停';
      timerEl.classList.add('running');
      tip.textContent = '专注中，别走开哦 🍅';
      pomo.timerId = setInterval(tick, 250);
    });

    SM.$('#focus-reset').addEventListener('click', () => {
      clearInterval(pomo.timerId);
      pomo.running = false;
      pomo.totalSec = Number(durSel.value) * 60;
      pomo.remainSec = pomo.totalSec;
      startBtn.textContent = '开始专注';
      timerEl.classList.remove('running');
      tip.textContent = '已重置，选一个任务开始吧';
      renderTime();
    });

    function tick() {
      pomo.remainSec = Math.max(0, Math.round((pomo.endAt - Date.now()) / 1000));
      renderTime();
      if (pomo.remainSec <= 0) {
        clearInterval(pomo.timerId);
        pomo.running = false;
        startBtn.textContent = '开始专注';
        timerEl.classList.remove('running');
        finish();
      }
    }

    async function finish() {
      tip.textContent = '太棒了，完成一段专注！🎉';
      SM.toast('🍅 专注完成！休息一下吧', 'success', 3500);
      beep();
      const minutes = Math.round(pomo.totalSec / 60);
      try {
        await SM.invoke('add_focus_session', {
          minutes,
          subject: null,
          taskId: pomo.taskId,
        });
        if (pomo.taskId) {
          await SM.invoke('inc_pomodoro', { taskId: pomo.taskId });
        }
      } catch (e) {
        SM.toast('记录失败：' + e, 'error');
      }
      pomo.taskId = null;
      pomo.remainSec = pomo.totalSec;
      renderTime();
      refreshAll();
    }

    function renderTime() {
      const s = pomo.remainSec;
      timerEl.textContent = `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
    }

    function beep() {
      try {
        const ctx = new (window.AudioContext || window.webkitAudioContext)();
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.frequency.value = 880;
        gain.gain.setValueAtTime(0.18, ctx.currentTime);
        gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.7);
        osc.start();
        osc.stop(ctx.currentTime + 0.75);
      } catch (e) {
        /* 声音不可用就算了 */
      }
    }

    renderTime();
  }

  function refreshAll() {
    renderDashboard();
    renderTasks();
  }

  // ---------- 注册视图 ----------
  SM.views.today = {
    show() {
      refreshAll();
    },
    init() {
      bindTaskForm();
      bindPomodoro();
    },
  };

  document.addEventListener('DOMContentLoaded', () => SM.views.today.init());
})();
