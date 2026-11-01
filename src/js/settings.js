/**
 * 设置视图：AI 服务配置 + 数据备份
 */
(function () {
  const SM = window.SM;

  async function loadConfig() {
    try {
      const cfg = await SM.invoke('get_ai_config');
      SM.$('#cfg-base-url').value = cfg.baseUrl || '';
      SM.$('#cfg-model').value = cfg.model || '';
      SM.$('#cfg-mode').value = cfg.mode || 'guide';
      const keyInput = SM.$('#cfg-api-key');
      keyInput.value = '';
      keyInput.placeholder = cfg.keySet ? '已设置（留空表示不修改）' : '粘贴你的 API Key';
    } catch (e) {
      SM.toast('读取配置失败：' + e, 'error');
    }
  }

  function bindActions() {
    SM.$('#btn-save-ai').addEventListener('click', async () => {
      const baseUrl = SM.$('#cfg-base-url').value.trim();
      const model = SM.$('#cfg-model').value.trim();
      const apiKey = SM.$('#cfg-api-key').value.trim();
      const mode = SM.$('#cfg-mode').value;
      if (!baseUrl || !model) {
        SM.toast('服务地址和模型名称都要填哦', 'warning');
        return;
      }
      try {
        await SM.invoke('set_ai_config', {
          baseUrl,
          apiKey: apiKey || null,
          model,
          mode,
        });
        SM.toast('AI 配置已保存 ✓', 'success');
        loadConfig();
      } catch (e) {
        SM.toast('保存失败：' + e, 'error');
      }
    });

    SM.$('#btn-test-ai').addEventListener('click', async () => {
      const result = SM.$('#ai-test-result');
      result.textContent = '测试中…';
      try {
        const msg = await SM.invoke('test_ai_connection');
        result.textContent = '✓ ' + msg;
        result.style.color = 'var(--green)';
      } catch (e) {
        result.textContent = '✗ ' + e;
        result.style.color = 'var(--red)';
      }
    });

    SM.$('#btn-export').addEventListener('click', async () => {
      if (!SM.hasTauri()) {
        SM.toast('浏览器预览模式不支持导出', 'warning');
        return;
      }
      try {
        const { save } = window.__TAURI__.dialog;
        const path = await save({
          title: '导出学伴数据',
          defaultPath: `studymate-backup-${SM.todayStr()}.json`,
          filters: [{ name: 'JSON 备份文件', extensions: ['json'] }],
        });
        if (!path) return;
        const msg = await SM.invoke('export_data', { path });
        SM.toast(msg, 'success');
      } catch (e) {
        SM.toast('导出失败：' + e, 'error');
      }
    });

    SM.$('#btn-import').addEventListener('click', async () => {
      if (!SM.hasTauri()) {
        SM.toast('浏览器预览模式不支持导入', 'warning');
        return;
      }
      const ok = await SM.confirm(
        '导入数据',
        '导入会覆盖当前的错题、卡片、任务和记录，且无法撤销。确定继续吗？建议先导出一份备份。',
        '覆盖导入'
      );
      if (!ok) return;
      try {
        const { open } = window.__TAURI__.dialog;
        const path = await open({
          title: '选择备份文件',
          filters: [{ name: 'JSON 备份文件', extensions: ['json'] }],
        });
        if (!path) return;
        const msg = await SM.invoke('import_data', { path });
        SM.toast(msg, 'success');
      } catch (e) {
        SM.toast('导入失败：' + e, 'error');
      }
    });
  }

  // ---------- 注册视图 ----------
  SM.views.settings = {
    show() {
      loadConfig();
    },
    init() {
      bindActions();
    },
  };

  document.addEventListener('DOMContentLoaded', () => SM.views.settings.init());
})();
