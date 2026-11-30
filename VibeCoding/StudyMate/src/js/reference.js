/**
 * 学科速查视图：数学公式 / 物理常量公式 / 化学 / 英语语法 / 古诗文 / 不规则动词
 */
(function () {
  const SM = window.SM;

  const CATEGORIES = [
    { key: 'math', label: '📐 数学公式' },
    { key: 'physics', label: '⚡ 物理' },
    { key: 'chemistry', label: '🧪 化学' },
    { key: 'english', label: '🔤 英语语法' },
    { key: 'verbs', label: '🔤 不规则动词' },
    { key: 'poems', label: '📜 古诗文' },
  ];

  // ---------- 数学 ----------
  const MATH = [
    {
      title: '🧮 代数',
      rows: [
        ['同底数幂乘除', 'aᵐ · aⁿ = aᵐ⁺ⁿ；aᵐ ÷ aⁿ = aᵐ⁻ⁿ；(aᵐ)ⁿ = aᵐⁿ；(ab)ⁿ = aⁿbⁿ'],
        ['平方差公式', '(a + b)(a − b) = a² − b²'],
        ['完全平方公式', '(a ± b)² = a² ± 2ab + b²'],
        ['一元二次方程求根公式', 'ax² + bx + c = 0（a≠0）⇒ x = (−b ± √(b²−4ac)) / 2a'],
        ['根的判别式', 'Δ = b² − 4ac：Δ>0 两不等实根；Δ=0 两相等实根；Δ<0 无实根'],
        ['韦达定理（根与系数）', 'x₁ + x₂ = −b/a；x₁ · x₂ = c/a'],
        ['二次函数顶点', 'y = ax² + bx + c 的顶点为 ( −b/2a , (4ac−b²)/4a )，对称轴 x = −b/2a'],
        ['科学记数法', 'a × 10ⁿ（1 ≤ |a| < 10，n 为整数）'],
      ],
    },
    {
      title: '📏 几何',
      rows: [
        ['勾股定理', 'Rt△ 中两直角边 a、b，斜边 c：a² + b² = c²'],
        ['三角形内角和 / 多边形内角和', '三角形 180°；n 边形 (n−2)×180°；任意多边形外角和 360°'],
        ['三角形面积', 'S = ½ × 底 × 高；S = ½ab·sinC（九年级锐角三角函数）'],
        ['锐角三角函数', 'sin30°=½，cos30°=√3/2，tan30°=√3/3；sin45°=cos45°=√2/2，tan45°=1；sin60°=√3/2，cos60°=½，tan60°=√3'],
        ['圆', '周长 C = 2πr；面积 S = πr²；弧长 l = nπr/180；扇形面积 S = nπr²/360'],
        ['圆周角定理', '同弧圆周角 = 圆心角的一半；直径所对圆周角为 90°'],
        ['角平分线 / 垂直平分线', '角平分线上的点到角两边距离相等；线段垂直平分线上的点到两端点距离相等'],
      ],
    },
    {
      title: '📊 统计',
      rows: [
        ['平均数', 'x̄ = (x₁ + x₂ + … + xₙ) / n'],
        ['加权平均数', 'x̄ = (x₁f₁ + x₂f₂ + …)/ (f₁ + f₂ + …)'],
        ['方差', 'S² = [(x₁−x̄)² + … + (xₙ−x̄)²] / n，方差越小越稳定'],
        ['常用单位换算', '1 h = 3600 s；1 km = 1000 m；1 m = 100 cm；1 t = 1000 kg；1 L = 1 dm³；1 mL = 1 cm³'],
      ],
    },
  ];

  // ---------- 物理 ----------
  const PHYSICS_CONSTANTS = [
    ['g（重力加速度）', '9.8 N/kg（计算常取 10 N/kg）'],
    ['真空中光速', 'c = 3×10⁸ m/s'],
    ['15℃ 空气中声速', '约 340 m/s'],
    ['标准大气压', '1.013×10⁵ Pa ≈ 760 mm 汞柱'],
    ['水的密度', '1.0×10³ kg/m³ = 1 g/cm³'],
    ['水的比热容', '4.2×10³ J/(kg·℃)'],
    ['冰水混合物 / 标准沸水温度', '0℃ / 100℃（标准大气压下）'],
    ['一节干电池电压 / 家庭电路电压', '1.5 V / 220 V'],
    ['对人体安全电压', '不高于 36 V'],
  ];

  const PHYSICS_FORMULAS = [
    ['速度', 'v = s / t'],
    ['密度', 'ρ = m / V ⇒ m = ρV'],
    ['压强', 'p = F / S；液体压强 p = ρgh'],
    ['浮力', 'F浮 = G排 = ρ液 g V排（阿基米德原理）；漂浮/悬浮时 F浮 = G'],
    ['功 / 功率', 'W = Fs；P = W / t = Fv'],
    ['机械效率', 'η = W有 / W总 × 100%'],
    ['热量', 'Q = cmΔt（吸放热）；Q放 = mq（燃料）'],
    ['欧姆定律', 'I = U / R'],
    ['电功 / 电功率', 'W = UIt；P = UI = I²R = U²/R'],
    ['焦耳定律', 'Q = I²Rt'],
  ];

  const PHYSICS_RULES = [
    '串联电路：电流处处相等（I=I₁=I₂）；总电压等于各部分之和（U=U₁+U₂）；总电阻 R=R₁+R₂',
    '并联电路：各支路电压相等（U=U₁=U₂）；干路电流等于支路之和（I=I₁+I₂）；1/R = 1/R₁ + 1/R₂',
    '凸透镜成像口诀：一倍焦距分虚实，二倍焦距分大小；u>2f 倒立缩小实像，f<u<2f 倒立放大实像，u<f 正立放大虚像',
    '串并联电流/电压/电阻规律在判断电表读数、故障分析时经常用到，先判断电路结构再动笔',
  ];

  // ---------- 化学 ----------
  const CHEMISTRY = [
    {
      title: '⚛️ 常用相对原子质量',
      rows: [
        ['常见元素', 'H-1，C-12，N-14，O-16，Na-23，Mg-24，Al-27，S-32，Cl-35.5，K-39，Ca-40，Fe-56，Cu-64，Zn-65，Ag-108，Ba-137'],
      ],
    },
    {
      title: '🔗 化合价口诀',
      rows: [
        ['口诀', '一价钾钠氯氢银，二价氧钙钡镁锌，三铝四硅五价磷，二三铁、二四碳，二四六硫都齐全，铜汞二价最常见'],
        ['原子团', 'OH⁻（-1）NO₃⁻（-1）CO₃²⁻（-2）SO₄²⁻（-2）NH₄⁺（+1）'],
      ],
    },
    {
      title: '🧫 常见沉淀与颜色',
      rows: [
        ['不溶于稀硝酸的白色沉淀', 'BaSO₄、AgCl'],
        ['溶于酸的白色沉淀', 'CaCO₃、BaCO₃、Mg(OH)₂'],
        ['有色沉淀', '蓝色 Cu(OH)₂；红褐色 Fe(OH)₃'],
        ['常见溶液/固体颜色', '含 Cu²⁺ 溶液呈蓝色；含 Fe³⁺ 呈黄色、Fe²⁺ 呈浅绿色；Fe₂O₃ 红棕色；CuO 黑色；Fe₃O₄ 黑色'],
      ],
    },
    {
      title: '🧷 重要规律',
      rows: [
        ['金属活动性顺序', '钾钙钠镁铝、锌铁锡铅（氢）、铜汞银铂金；前面金属能置换后面的金属'],
        ['质量守恒', '反应前后原子的种类、数目、质量均不变'],
        ['燃烧三条件', '可燃物 + 与氧气接触 + 温度达到着火点'],
        ['灭火思路', '破坏任意一个燃烧条件：清除可燃物、隔绝氧气、降温到着火点以下'],
        ['铁生锈条件', '同时接触氧气和水；防锈 = 隔氧或隔水'],
        ['CO₂ 检验', '通入澄清石灰水变浑浊（生成 CaCO₃）'],
      ],
    },
  ];

  // ---------- 英语语法 ----------
  const TENSES = [
    ['一般现在时', '主语 + 动词原形 / 三单 +s', 'She studies English every day.'],
    ['一般过去时', '主语 + 动词过去式', 'He went to Beijing last week.'],
    ['一般将来时', 'will + 动词原形 / be going to', 'I will call you tonight.'],
    ['现在进行时', 'am/is/are + V-ing', 'They are playing basketball now.'],
    ['过去进行时', 'was/were + V-ing', 'I was reading at 8 last night.'],
    ['现在完成时', 'have/has + 过去分词', 'I have finished my homework.'],
    ['过去完成时', 'had + 过去分词', 'He had left when I arrived.'],
    ['过去将来时', 'would + 动词原形', 'She said she would come.'],
  ];

  const GRAMMAR_TIPS = [
    ['比较级变化', '单音节 +er/-est（tall→taller→tallest）；以 e 结尾 +r/st（nice→nicer）；重读闭音节双写尾字母（big→bigger）；多音节加 more/most'],
    ['常见不可数名词', 'advice, news, information, homework, housework, progress, fun（谓语用单数，不能加 a / -s）'],
    ['both / all / neither / none', 'both… and…（两者都）；neither… nor…（两者都不）；all（三者以上都）；none（三者以上都不）'],
    ['宾语从句三步', '① 用 that/if/whether/特殊疑问词连接；② 陈述语序（不能用疑问语序）；③ 主句过去时从句用相应过去时态'],
  ];

  // ---------- 不规则动词 ----------
  const VERBS = [
    ['am / is', 'was', 'been', '是'],
    ['are', 'were', 'been', '是'],
    ['begin', 'began', 'begun', '开始'],
    ['break', 'broke', 'broken', '打破'],
    ['bring', 'brought', 'brought', '带来'],
    ['build', 'built', 'built', '建造'],
    ['buy', 'bought', 'bought', '买'],
    ['catch', 'caught', 'caught', '抓住'],
    ['choose', 'chose', 'chosen', '选择'],
    ['come', 'came', 'come', '来'],
    ['do', 'did', 'done', '做'],
    ['draw', 'drew', 'drawn', '画'],
    ['drink', 'drank', 'drunk', '喝'],
    ['drive', 'drove', 'driven', '驾驶'],
    ['eat', 'ate', 'eaten', '吃'],
    ['fall', 'fell', 'fallen', '落下'],
    ['feel', 'felt', 'felt', '感觉'],
    ['find', 'found', 'found', '找到'],
    ['fly', 'flew', 'flown', '飞'],
    ['forget', 'forgot', 'forgotten', '忘记'],
    ['get', 'got', 'gotten / got', '得到'],
    ['give', 'gave', 'given', '给'],
    ['go', 'went', 'gone', '去'],
    ['have', 'had', 'had', '有'],
    ['hear', 'heard', 'heard', '听见'],
    ['hold', 'held', 'held', '握住'],
    ['keep', 'kept', 'kept', '保持'],
    ['know', 'knew', 'known', '知道'],
    ['leave', 'left', 'left', '离开'],
    ['lose', 'lost', 'lost', '丢失'],
    ['make', 'made', 'made', '制作'],
    ['meet', 'met', 'met', '遇见'],
    ['pay', 'paid', 'paid', '支付'],
    ['put', 'put', 'put', '放'],
    ['read', 'read', 'read', '读（过去式、分词拼写相同，读音 /red/）'],
    ['run', 'ran', 'run', '跑'],
    ['say', 'said', 'said', '说'],
    ['see', 'saw', 'seen', '看见'],
    ['sell', 'sold', 'sold', '卖'],
    ['send', 'sent', 'sent', '发送'],
    ['sit', 'sat', 'sat', '坐'],
    ['sleep', 'slept', 'slept', '睡觉'],
    ['speak', 'spoke', 'spoken', '说（某种语言）'],
    ['spend', 'spent', 'spent', '花费'],
    ['stand', 'stood', 'stood', '站立'],
    ['swim', 'swam', 'swum', '游泳'],
    ['take', 'took', 'taken', '拿走'],
    ['teach', 'taught', 'taught', '教'],
    ['tell', 'told', 'told', '告诉'],
    ['think', 'thought', 'thought', '想'],
    ['throw', 'threw', 'thrown', '扔'],
    ['understand', 'understood', 'understood', '理解'],
    ['wear', 'wore', 'worn', '穿着'],
    ['win', 'won', 'won', '赢得'],
    ['write', 'wrote', 'written', '写'],
  ];

  // ---------- 渲染 ----------
  function renderTabs() {
    const box = SM.$('#ref-tabs');
    box.innerHTML = CATEGORIES.map(
      (c) =>
        `<button class="chip ${SM.state.refCategory === c.key ? 'active' : ''}" data-key="${c.key}">${c.label}</button>`
    ).join('');
    SM.$$('button', box).forEach((chip) => {
      chip.addEventListener('click', () => {
        SM.state.refCategory = chip.dataset.key;
        renderTabs();
        renderContent();
      });
    });
  }

  function group(title, rows, isTable) {
    const body = isTable
      ? `<table class="ref-table"><tr><th style="width:220px">项目</th><th>内容</th></tr>${rows
          .map((r) => `<tr><td class="f">${r[0]}</td><td>${SM.esc(r[1])}</td></tr>`)
          .join('')}</table>`
      : rows.map((r) => `<div class="ref-item"><div class="k">${r[0]}</div><div class="v">${SM.esc(r[1])}</div></div>`).join('');
    return `<div class="ref-group"><h3>${title}</h3>${body}</div>`;
  }

  async function renderContent() {
    const box = SM.$('#ref-content');
    const key = SM.state.refCategory;
    if (key === 'math') {
      box.innerHTML = MATH.map((g) => group(g.title, g.rows, false)).join('');
    } else if (key === 'physics') {
      box.innerHTML =
        group('🔢 常用常数', PHYSICS_CONSTANTS, true) +
        group('🧮 核心公式', PHYSICS_FORMULAS, true) +
        group('📌 电路与透镜要点', PHYSICS_RULES.map((r) => ['•', r]), false);
    } else if (key === 'chemistry') {
      box.innerHTML = CHEMISTRY.map((g) => group(g.title, g.rows, true)).join('');
    } else if (key === 'english') {
      box.innerHTML =
        group('⏱ 九大时态', TENSES.map((t) => [t[0], `${t[1]}\n例：${t[2]}`]), false) +
        group('💡 易混语法点', GRAMMAR_TIPS, false);
    } else if (key === 'verbs') {
      box.innerHTML = `<div class="ref-group"><h3>🔤 常见不规则动词表（原形 → 过去式 → 过去分词）</h3>
        <table class="ref-table"><tr><th>原形</th><th>过去式</th><th>过去分词</th><th>含义</th></tr>
        ${VERBS.map((v) => `<tr><td class="f">${v[0]}</td><td class="f">${v[1]}</td><td class="f">${v[2]}</td><td>${SM.esc(v[3])}</td></tr>`).join('')}
        </table></div>`;
    } else if (key === 'poems') {
      let poems = [];
      try {
        poems = await SM.invoke('list_cards', { deck: '古诗文' });
      } catch (e) {
        /* 忽略 */
      }
      box.innerHTML = `<div class="ref-group"><h3>📜 常考古诗文（点击标题展开全文）</h3>${
        poems.length
          ? poems
              .map(
                (p) => `<div class="poem-block" data-id="${p.id}">
                  <div class="poem-title">📖 ${SM.esc(p.front)}</div>
                  <div class="poem-text">${SM.esc(p.back)}</div>
                </div>`
              )
              .join('')
          : '<div class="empty">暂无内容</div>'
      }</div>`;
      SM.$$('.poem-block', box).forEach((el) => {
        SM.$('.poem-title', el).addEventListener('click', () => el.classList.toggle('open'));
      });
    }
  }

  // ---------- 注册视图 ----------
  SM.views.reference = {
    show() {
      renderTabs();
      renderContent();
    },
  };
})();
