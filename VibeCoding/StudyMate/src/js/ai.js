/**
 * 问 AI 视图：学科 + 模式 + 对话流
 */
(function () {
  const SM = window.SM;
  let messages = []; // {role: 'user'|'ai'|'error', text}
  let currentMode = 'guide';
  let aiKeySet = false;
  let busy = false;

  function renderChat() {
    const box = SM.$('#ai-chat');
    if (messages.length === 0) {
      box.innerHTML = `<div class="chat-empty">
        <div class="emoji">🧑‍🏫</div>
        <div>你好呀，我是学伴老师！</div>
        <div class="muted">把不会的题或知识点发给我，我带你一步步想明白</div>
      </div>`;
      return;
    }
    box.innerHTML = messages
      .map((m) => {
        const avatar = m.role === 'user' ? '🧑‍🎓' : m.role === 'error' ? '⚠️' : '🧑‍🏫';
        return `<div class="msg ${m.role === 'user' ? 'user' : m.role === 'error' ? 'ai error' : 'ai'}">
          <div class="avatar">${avatar}</div>
          <div class="bubble">${SM.esc(m.text)}</div>
        </div>`;
      })
      .join('');
    box.scrollTop = box.scrollHeight;
  }

  function appendLoading() {
    const box = SM.$('#ai-chat');
    const empty = SM.$('.chat-empty', box);
    if (empty) empty.remove();
    const div = document.createElement('div');
    div.className = 'msg ai';
    div.id = 'ai-loading';
    div.innerHTML = `<div class="avatar">🧑‍🏫</div><div class="bubble">学伴老师思考中<span class="dots">…</span></div>`;
    box.appendChild(div);
    box.scrollTop = box.scrollHeight;
  }

  function removeLoading() {
    const el = SM.$('#ai-loading');
    if (el) el.remove();
  }

  async function send() {
    if (busy) {
      SM.toast('老师正在回答上一个问题，稍等一下下', 'warning');
      return;
    }
    const input = SM.$('#ai-input');
    const question = input.value.trim();
    if (!question) return;
    if (!aiKeySet) {
      SM.toast('先到「设置」配置 AI 服务，再来提问', 'warning');
      return;
    }

    const subject = SM.$('#ai-subject').value;
    busy = true;
    SM.$('#ai-send').disabled = true;
    messages.push({ role: 'user', text: question });
    input.value = '';
    renderChat();
    appendLoading();

    try {
      const answer = await SM.invoke('ai_chat', {
        subject,
        question,
        mode: currentMode,
      });
      messages.push({ role: 'ai', text: answer });
    } catch (e) {
      messages.push({ role: 'error', text: String(e) });
    } finally {
      removeLoading();
      renderChat();
      busy = false;
      SM.$('#ai-send').disabled = false;
    }
  }

  function bindComposer() {
    SM.$('#ai-send').addEventListener('click', send);
    SM.$('#ai-input').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        send();
      }
    });
    SM.$('#btn-clear-chat').addEventListener('click', () => {
      messages = [];
      renderChat();
    });
    SM.$$('.mode-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        currentMode = btn.dataset.mode;
        SM.$$('.mode-btn').forEach((b) => b.classList.toggle('active', b === btn));
      });
    });
  }

  // ---------- 注册视图 ----------
  SM.views.ai = {
    async show() {
      try {
        const cfg = await SM.invoke('get_ai_config');
        aiKeySet = !!cfg.keySet;
        SM.$('#ai-setup-banner').classList.toggle('hidden', aiKeySet);
        if (cfg.mode) {
          currentMode = cfg.mode;
          SM.$$('.mode-btn').forEach((b) => b.classList.toggle('active', b.dataset.mode === currentMode));
        }
      } catch (e) {
        SM.$('#ai-setup-banner').classList.remove('hidden');
      }

      // 从错题本带过来的问题
      if (SM.state.aiPendingQuestion) {
        SM.$('#ai-input').value = SM.state.aiPendingQuestion;
        SM.state.aiPendingQuestion = null;
        SM.$('#ai-input').focus();
      }
      renderChat();
    },
    init() {
      bindComposer();
      renderChat();
    },
  };

  document.addEventListener('DOMContentLoaded', () => SM.views.ai.init());
})();
