// ==================== 全局状态 ====================
let currentState = null;
let selectedIndices = new Set();
let botStrategies = [];
let balances = [];
let playableIndices = [];
let autoPassTimer = null;
let mustPass = false;
let isAutoMode = false;
let accessCode = '';
let gameMode = 'single'; // 'single' or 'multi'
let roomId = '';
let playerId = '';
let playerName = '';
let ws = null;

// 趣味功能状态
let winStreak = 0;
let totalGames = 0;
let totalWins = 0;
let bombsUsed = 0;
let straightsPlayed = 0;
let achievements = new Set();
let lastPlayType = null;

const SUITS = ['♠', '♥', '♣', '♦'];
const ACCESS_CODE = '666paodekuai';

// ==================== 成就系统 ====================
const ACHIEVEMENTS = {
    first_win: { name: '初出茅庐', desc: '赢得第一场', icon: '🎯' },
    win_streak_3: { name: '连战连捷', desc: '连胜3局', icon: '🔥' },
    win_streak_5: { name: '势如破竹', desc: '连胜5局', icon: '⚡' },
    win_streak_10: { name: '无人能挡', desc: '连胜10局', icon: '👑' },
    bomb_master: { name: '炸弹专家', desc: '使用10次炸弹', icon: '💣' },
    straight_lover: { name: '顺子达人', desc: '打出10次顺子', icon: '📊' },
    perfect_win: { name: '完美胜利', desc: '对手剩余10张以上时获胜', icon: '✨' },
    comeback: { name: '绝地反击', desc: '只剩1张牌时获胜', icon: '🦸' },
    speed_demon: { name: '闪电出牌', desc: '3秒内完成出牌', icon: '⏱️' },
    ten_games: { name: '游戏老手', desc: '游玩10局', icon: '🎮' },
};

function checkAchievements(gameResult) {
    const newAchievements = [];
    
    // 第一次胜利
    if (gameResult.winner === 0 && !achievements.has('first_win')) {
        achievements.add('first_win');
        newAchievements.push('first_win');
    }
    
    // 连胜成就
    if (winStreak >= 3 && !achievements.has('win_streak_3')) {
        achievements.add('win_streak_3');
        newAchievements.push('win_streak_3');
    }
    if (winStreak >= 5 && !achievements.has('win_streak_5')) {
        achievements.add('win_streak_5');
        newAchievements.push('win_streak_5');
    }
    if (winStreak >= 10 && !achievements.has('win_streak_10')) {
        achievements.add('win_streak_10');
        newAchievements.push('win_streak_10');
    }
    
    // 炸弹专家
    if (bombsUsed >= 10 && !achievements.has('bomb_master')) {
        achievements.add('bomb_master');
        newAchievements.push('bomb_master');
    }
    
    // 顺子达人
    if (straightsPlayed >= 10 && !achievements.has('straight_lover')) {
        achievements.add('straight_lover');
        newAchievements.push('straight_lover');
    }
    
    // 完美胜利
    if (gameResult.winner === 0) {
        const maxRemaining = Math.max(...gameResult.remaining_cards.slice(1));
        if (maxRemaining >= 10 && !achievements.has('perfect_win')) {
            achievements.add('perfect_win');
            newAchievements.push('perfect_win');
        }
    }
    
    // 10局游戏
    if (totalGames >= 10 && !achievements.has('ten_games')) {
        achievements.add('ten_games');
        newAchievements.push('ten_games');
    }
    
    // 显示成就
    newAchievements.forEach((id, idx) => {
        setTimeout(() => showAchievement(id), idx * 2000);
    });
}

function showAchievement(id) {
    const ach = ACHIEVEMENTS[id];
    if (!ach) return;
    
    const popup = document.getElementById('achievement-popup');
    popup.innerHTML = `
        <div class="achievement-icon">${ach.icon}</div>
        <div class="achievement-text">
            <div class="achievement-title">成就解锁!</div>
            <div class="achievement-name">${ach.name}</div>
            <div class="achievement-desc">${ach.desc}</div>
        </div>
    `;
    popup.classList.remove('hidden');
    popup.classList.add('show');
    
    setTimeout(() => {
        popup.classList.remove('show');
        popup.classList.add('hidden');
    }, 3000);
}

// ==================== 表情系统 ====================
function sendEmoji(emoji) {
    const container = document.getElementById('floating-emoji');
    const el = document.createElement('div');
    el.className = 'emoji-float';
    el.innerText = emoji;
    el.style.left = (30 + Math.random() * 40) + '%';
    container.appendChild(el);
    
    setTimeout(() => el.remove(), 2000);
    
    // 多人模式下广播
    if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ type: 'emoji', emoji }));
    }
}

function showEmojiFromPlayer(playerIdx, emoji) {
    const playerEl = document.getElementById(`player-${playerIdx}`);
    if (!playerEl) return;
    
    const bubble = document.createElement('div');
    bubble.className = 'emoji-bubble';
    bubble.innerText = emoji;
    playerEl.appendChild(bubble);
    
    setTimeout(() => bubble.remove(), 2000);
}

// ==================== 连胜系统 ====================
function updateWinStreak(isWin) {
    if (isWin) {
        winStreak++;
        totalWins++;
        if (winStreak >= 2) {
            showWinStreak();
        }
    } else {
        winStreak = 0;
    }
    totalGames++;
    saveStats();
}

function showWinStreak() {
    const el = document.getElementById('win-streak');
    let streakText = `🔥 ${winStreak}连胜!`;
    if (winStreak >= 5) streakText = `⚡ ${winStreak}连胜!!`;
    if (winStreak >= 10) streakText = `👑 ${winStreak}连胜!!!`;
    
    el.innerText = streakText;
    el.classList.remove('hidden');
    el.classList.add('show');
    
    setTimeout(() => {
        el.classList.remove('show');
        el.classList.add('hidden');
    }, 3000);
}

// ==================== 特殊牌型彩蛋 ====================
function checkSpecialPlay(playType) {
    if (!playType) return;
    
    const key = Object.keys(playType)[0];
    
    // 火箭（双王）
    if (key === 'Bomb') {
        const count = playType.Bomb[1];
        if (count >= 4) {
            showSpecialEffect('rocket', '🚀 火箭发射!');
        }
        bombsUsed++;
    }
    
    // 顺子
    if (key === 'Straight') {
        const len = playType.Straight[1];
        straightsPlayed++;
        if (len >= 7) {
            showSpecialEffect('dragon', '🐉 神龙摆尾!');
        } else if (len >= 5) {
            showSpecialEffect('straight', '✨ 完美顺子!');
        }
    }
    
    lastPlayType = key;
}

function showSpecialEffect(type, text) {
    const layer = document.getElementById('animation-layer');
    const effect = document.createElement('div');
    effect.className = `special-effect ${type}`;
    effect.innerText = text;
    layer.appendChild(effect);
    
    setTimeout(() => effect.remove(), 2000);
}

// ==================== 统计持久化 ====================
function saveStats() {
    const stats = {
        winStreak, totalGames, totalWins, bombsUsed, straightsPlayed,
        achievements: Array.from(achievements)
    };
    localStorage.setItem('pdk_stats', JSON.stringify(stats));
}

function loadStats() {
    try {
        const stats = JSON.parse(localStorage.getItem('pdk_stats') || '{}');
        winStreak = stats.winStreak || 0;
        totalGames = stats.totalGames || 0;
        totalWins = stats.totalWins || 0;
        bombsUsed = stats.bombsUsed || 0;
        straightsPlayed = stats.straightsPlayed || 0;
        achievements = new Set(stats.achievements || []);
    } catch (e) {}
}

// 加载统计
loadStats();

// ==================== 设置系统 ====================
let settings = {
    difficulty: 'normal',
    timerSeconds: 30,
    soundEnabled: true,
    animationEnabled: true
};
let countdownInterval = null;
let countdownRemaining = 0;

function loadSettings() {
    try {
        const saved = JSON.parse(localStorage.getItem('pdk_settings') || '{}');
        settings = { ...settings, ...saved };
    } catch (e) {}
}

function saveSettings() {
    localStorage.setItem('pdk_settings', JSON.stringify(settings));
}

loadSettings();

function setDifficulty() {
    settings.difficulty = document.getElementById('difficulty-select').value;
    saveSettings();
}

function setTimer() {
    settings.timerSeconds = parseInt(document.getElementById('timer-select').value);
    saveSettings();
}

function toggleSound() {
    settings.soundEnabled = document.getElementById('sound-toggle').checked;
    saveSettings();
}

function toggleAnimation() {
    settings.animationEnabled = document.getElementById('animation-toggle').checked;
    saveSettings();
}

// ==================== 面板控制 ====================
function togglePanel(panelId) {
    const panels = ['stats-panel', 'settings-panel', 'achievements-panel'];
    panels.forEach(id => {
        const el = document.getElementById(id);
        if (id === panelId) {
            el.classList.toggle('hidden');
            if (!el.classList.contains('hidden') && id === 'stats-panel') {
                updateStatsPanel();
            }
            if (!el.classList.contains('hidden') && id === 'achievements-panel') {
                updateAchievementsPanel();
            }
        } else {
            el.classList.add('hidden');
        }
    });
}

function toggleStats() { togglePanel('stats-panel'); }
function toggleSettings() { togglePanel('settings-panel'); }
function toggleAchievements() { togglePanel('achievements-panel'); }

function updateStatsPanel() {
    document.getElementById('stat-total').innerText = totalGames;
    document.getElementById('stat-wins').innerText = totalWins;
    document.getElementById('stat-winrate').innerText = totalGames > 0 
        ? Math.round(totalWins / totalGames * 100) + '%' 
        : '0%';
    document.getElementById('stat-streak').innerText = winStreak;
    document.getElementById('stat-bombs').innerText = bombsUsed;
    document.getElementById('stat-straights').innerText = straightsPlayed;
}

function updateAchievementsPanel() {
    const list = document.getElementById('achievements-list');
    list.innerHTML = Object.entries(ACHIEVEMENTS).map(([id, ach]) => {
        const unlocked = achievements.has(id);
        return `<div class="achievement-item ${unlocked ? 'unlocked' : 'locked'}">
            <span class="ach-icon">${ach.icon}</span>
            <div class="ach-info">
                <div class="ach-name">${ach.name}</div>
                <div class="ach-desc">${ach.desc}</div>
            </div>
            ${unlocked ? '<span class="ach-check">✓</span>' : ''}
        </div>`;
    }).join('');
}

function resetStats() {
    if (!confirm('确定要重置所有统计数据吗？')) return;
    winStreak = 0;
    totalGames = 0;
    totalWins = 0;
    bombsUsed = 0;
    straightsPlayed = 0;
    achievements = new Set();
    saveStats();
    updateStatsPanel();
    updateAchievementsPanel();
}

// ==================== 倒计时系统 ====================
function startCountdown() {
    if (settings.timerSeconds <= 0) return;
    
    stopCountdown();
    countdownRemaining = settings.timerSeconds;
    
    const timerEl = document.getElementById('countdown-timer');
    const barEl = document.getElementById('countdown-bar');
    const textEl = document.getElementById('countdown-text');
    
    timerEl.classList.remove('hidden');
    textEl.innerText = countdownRemaining;
    barEl.style.width = '100%';
    
    countdownInterval = setInterval(() => {
        countdownRemaining--;
        textEl.innerText = countdownRemaining;
        barEl.style.width = (countdownRemaining / settings.timerSeconds * 100) + '%';
        
        if (countdownRemaining <= 5) {
            barEl.classList.add('danger');
        }
        
        if (countdownRemaining <= 0) {
            stopCountdown();
            // 超时自动不出
            if (currentState && !currentState.game_over && currentState.current_player === 0) {
                passTurn();
            }
        }
    }, 1000);
}

function stopCountdown() {
    if (countdownInterval) {
        clearInterval(countdownInterval);
        countdownInterval = null;
    }
    const timerEl = document.getElementById('countdown-timer');
    timerEl.classList.add('hidden');
    document.getElementById('countdown-bar').classList.remove('danger');
}

// ==================== 登录系统 ====================
function tryLogin() {
    const code = document.getElementById('access-code').value;
    if (code === ACCESS_CODE) {
        accessCode = code;
        document.getElementById('login-container').style.display = 'none';
        document.getElementById('mode-container').style.display = 'flex';
    } else {
        document.getElementById('login-error').innerText = '访问码错误';
        shakeElement(document.getElementById('login-box'));
    }
}

function enterSingleMode() {
    gameMode = 'single';
    document.getElementById('mode-container').style.display = 'none';
    document.getElementById('game-container').style.display = 'block';
}

function showRoomInput() {
    document.getElementById('room-input').style.display = 'block';
}

async function joinRoom() {
    roomId = document.getElementById('room-id').value.trim();
    playerName = document.getElementById('player-name').value.trim() || '玩家';
    
    if (!roomId) {
        alert('请输入房间号');
        return;
    }
    
    const res = await fetch('/api/room/join', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ room_id: roomId, player_name: playerName, access_code: accessCode })
    });
    const data = await res.json();
    
    if (data.success) {
        playerId = data.player_id;
        gameMode = 'multi';
        document.getElementById('mode-container').style.display = 'none';
        document.getElementById('room-container').style.display = 'flex';
        document.getElementById('room-id-display').innerText = roomId;
        updateRoomUI(data.room_state);
        connectWebSocket();
    } else {
        alert(data.error || '加入房间失败');
    }
}

function connectWebSocket() {
    const protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
    ws = new WebSocket(`${protocol}//${location.host}/ws?room_id=${roomId}&player_id=${playerId}`);
    
    ws.onmessage = (e) => {
        const msg = JSON.parse(e.data);
        if (msg.type === 'room_state' || msg.type === 'player_joined' || msg.type === 'player_left') {
            updateRoomUI(msg.room_state);
        } else if (msg.type === 'game_started' || msg.type === 'play_made') {
            if (msg.room_state.game_in_progress) {
                document.getElementById('room-container').style.display = 'none';
                document.getElementById('game-container').style.display = 'block';
                currentState = msg.room_state.game_state;
                botStrategies = msg.room_state.strategies;
                render();
            }
        }
    };
    
    ws.onclose = () => setTimeout(connectWebSocket, 3000);
}

function updateRoomUI(roomState) {
    const playersDiv = document.getElementById('room-players');
    playersDiv.innerHTML = roomState.players.map(p => 
        `<div class="room-player ${p.is_spectator ? 'spectator' : ''}">
            ${p.name} ${p.seat !== null ? `(座位${p.seat + 1})` : '(观众)'}
        </div>`
    ).join('');
    
    const seated = roomState.players.filter(p => p.seat !== null).length;
    if (seated >= 2 && !roomState.game_in_progress) {
        document.getElementById('btn-start-room').style.display = 'block';
        document.getElementById('room-status').innerText = `${seated}人已就座，可以开始`;
    } else {
        document.getElementById('btn-start-room').style.display = 'none';
        document.getElementById('room-status').innerText = roomState.game_in_progress ? '游戏进行中...' : '等待玩家加入...';
    }
}

async function startRoomGame() {
    await fetch('/api/room/start', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ room_id: roomId })
    });
}

// ==================== 动画和音效 ====================
function playSound(id) {
    try { document.getElementById(id)?.play(); } catch(e) {}
}

function shakeElement(el) {
    el.classList.add('shake');
    setTimeout(() => el.classList.remove('shake'), 500);
}

function showBombEffect() {
    const effect = document.getElementById('bomb-effect');
    effect.classList.remove('hidden');
    effect.innerHTML = '💥💣💥';
    playSound('sound-bomb');
    document.getElementById('table').classList.add('shake');
    setTimeout(() => {
        effect.classList.add('hidden');
        document.getElementById('table').classList.remove('shake');
    }, 800);
}

function showVictoryEffect(isWin) {
    const effect = document.getElementById('victory-effect');
    effect.classList.remove('hidden');
    if (isWin) {
        effect.innerHTML = '🎉🏆🎉<br>胜利!';
        playSound('sound-win');
        createConfetti();
    } else {
        effect.innerHTML = '💀<br>失败';
    }
    setTimeout(() => effect.classList.add('hidden'), 3000);
}

function createConfetti() {
    const layer = document.getElementById('animation-layer');
    for (let i = 0; i < 50; i++) {
        const conf = document.createElement('div');
        conf.className = 'confetti';
        conf.style.left = Math.random() * 100 + '%';
        conf.style.animationDelay = Math.random() * 2 + 's';
        conf.style.background = ['#f1c40f', '#e74c3c', '#3498db', '#2ecc71'][Math.floor(Math.random() * 4)];
        layer.appendChild(conf);
    }
    setTimeout(() => layer.innerHTML = '', 3000);
}

function animateCardToCenter(cardEl) {
    const clone = cardEl.cloneNode(true);
    const rect = cardEl.getBoundingClientRect();
    clone.style.position = 'fixed';
    clone.style.left = rect.left + 'px';
    clone.style.top = rect.top + 'px';
    clone.style.transition = 'all 0.3s ease-out';
    clone.style.zIndex = '1000';
    document.body.appendChild(clone);
    
    setTimeout(() => {
        clone.style.left = '50%';
        clone.style.top = '40%';
        clone.style.transform = 'translate(-50%, -50%)';
    }, 10);
    
    setTimeout(() => clone.remove(), 400);
    playSound('sound-play');
}

async function startGame() {
    const res = await fetch('/api/new_game', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ player_count: 4, conservative_prob: 0.0, has_conservative: false })
    });
    if (res.ok) {
        const data = await res.json();
        botStrategies = data.strategies || [];
        balances = data.balances || [0,0,0,0];
        document.getElementById('btn-start').style.display = 'none';
        document.getElementById('game-controls').style.display = 'block';
        document.getElementById('strategy-select').style.display = 'block';
        isAutoMode = false;
        document.getElementById('strategy-dropdown').value = 'manual';
        updateState();
    }
}

async function updateState() {
    const res = await fetch('/api/state');
    const data = await res.json();
    if (!data) return;
    currentState = data;
    
    // 检查可出牌情况
    if (!data.game_over && data.current_player === 0) {
        await checkCanPlay();
    }
    
    render();
    
    if (!data.game_over && data.current_player !== 0) {
        setTimeout(playBot, 600);
    } else if (!data.game_over && data.current_player === 0) {
        handleMyTurn();
    }
}

async function checkCanPlay() {
    const res = await fetch('/api/can_play');
    const data = await res.json();
    playableIndices = data.playable_indices || [];
    mustPass = data.must_pass || false;
}

function handleMyTurn() {
    if (autoPassTimer) { clearTimeout(autoPassTimer); autoPassTimer = null; }
    
    if (isAutoMode) {
        // 托管模式：自动出牌
        stopCountdown();
        setTimeout(autoPlayHuman, 500);
        return;
    }
    
    // 启动倒计时
    startCountdown();
    
    if (mustPass) {
        // 要不起，3秒后自动不出
        document.getElementById('status-text').innerText = "⏳ 要不起！3秒后自动不出...";
        autoPassTimer = setTimeout(() => {
            passTurn();
        }, 3000);
    }
}

// 提示功能：自动选择可出的牌
async function hintPlay() {
    if (!currentState || currentState.game_over || currentState.current_player !== 0) return;
    if (mustPass) {
        // 要不起时提示不出
        passTurn();
        return;
    }
    
    // 清除当前选择
    selectedIndices.clear();
    
    // 如果有可出的牌，选择第一个可出组合
    if (playableIndices.length > 0) {
        // 简单策略：选择第一张可出的牌
        const firstPlayable = playableIndices[0];
        selectedIndices.add(firstPlayable);
        
        // 尝试扩展为更好的组合
        await validateSelection();
        
        // 如果单张无效，尝试找对子或顺子
        const btn = document.querySelector('.btn-play');
        if (btn.disabled && playableIndices.length > 1) {
            // 找相同点数的牌组成对子
            const myCards = currentState.hands[0].cards;
            const firstCard = myCards[firstPlayable];
            
            for (let i = 0; i < myCards.length; i++) {
                if (i !== firstPlayable && myCards[i].rank === firstCard.rank) {
                    selectedIndices.add(i);
                    await validateSelection();
                    if (!btn.disabled) break;
                }
            }
        }
    }
    
    render();
}

async function autoPlayHuman() {
    const res = await fetch('/api/auto_play', { method: 'POST' });
    const data = await res.json();
    if (data.error) return;
    if (data.state) {
        currentState = data.state;
        balances = data.balances || balances;
    }
    render();
    
    if (!currentState.game_over && currentState.current_player !== 0) {
        setTimeout(playBot, 600);
    } else if (!currentState.game_over && currentState.current_player === 0) {
        handleMyTurn();
    }
}

async function playBot() {
    if (currentState.game_over || currentState.current_player === 0) return;
    
    const res = await fetch('/api/bot', { method: 'POST' });
    const data = await res.json();
    if (data.error) return;
    if (data.state) {
        currentState = data.state;
        balances = data.balances || balances;
    } else {
        currentState = data;
    }
    
    if (!currentState.game_over && currentState.current_player === 0) {
        await checkCanPlay();
    }
    render();
    
    if (!currentState.game_over && currentState.current_player !== 0) {
        setTimeout(playBot, 600);
    } else if (!currentState.game_over && currentState.current_player === 0) {
        handleMyTurn();
    }
}

async function validateSelection() {
    const indices = Array.from(selectedIndices).sort((a, b) => a - b);
    const hintDiv = document.getElementById('play-type-hint');
    
    if (indices.length === 0) {
        updatePlayButton(false);
        hintDiv.innerText = '';
        return;
    }
    
    const res = await fetch('/api/validate', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ card_indices: indices })
    });
    const data = await res.json();
    updatePlayButton(data.valid);
    
    // 显示牌型提示
    if (data.valid && data.play_type) {
        hintDiv.innerText = formatPlayType(data.play_type);
        hintDiv.className = 'valid';
    } else if (data.reason) {
        hintDiv.innerText = data.reason;
        hintDiv.className = 'invalid';
    } else {
        hintDiv.innerText = '';
    }
}

function formatPlayType(typeStr) {
    // 解析 "Single(Seven)" 或 "Straight(Seven, 5)" 格式
    if (typeStr.startsWith('Single')) {
        const rank = typeStr.match(/Single\((\w+)\)/)?.[1];
        return `单张 ${rankToDisplay(rank)}`;
    } else if (typeStr.startsWith('Pair')) {
        const rank = typeStr.match(/Pair\((\w+)\)/)?.[1];
        return `对子 ${rankToDisplay(rank)}${rankToDisplay(rank)}`;
    } else if (typeStr.startsWith('Bomb')) {
        const match = typeStr.match(/Bomb\((\w+), (\d+)\)/);
        if (match) {
            return `💣 炸弹 ${rankToDisplay(match[1])} x${match[2]}`;
        }
    } else if (typeStr.startsWith('Straight')) {
        const match = typeStr.match(/Straight\((\w+), (\d+)\)/);
        if (match) {
            const start = match[1];
            const len = parseInt(match[2]);
            const ranks = getStraightRanks(start, len);
            return `顺子 ${ranks.join('')}`;
        }
    }
    return typeStr;
}

function rankToDisplay(rank) {
    const map = {
        'Three': '3', 'Four': '4', 'Five': '5', 'Six': '6', 'Seven': '7',
        'Eight': '8', 'Nine': '9', 'Ten': '10', 'Jack': 'J', 'Queen': 'Q',
        'King': 'K', 'Ace': 'A', 'Two': '2', 'JokerSmall': 'w', 'JokerBig': 'W'
    };
    return map[rank] || rank;
}

function getStraightRanks(startRank, len) {
    const order = ['3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K', 'A'];
    const startIdx = ['Three', 'Four', 'Five', 'Six', 'Seven', 'Eight', 'Nine', 'Ten', 'Jack', 'Queen', 'King', 'Ace']
        .indexOf(startRank);
    if (startIdx === -1) return [];
    return order.slice(startIdx, startIdx + len);
}

function updatePlayButton(valid) {
    const btn = document.querySelector('.btn-play');
    btn.disabled = !valid;
    btn.style.opacity = valid ? 1 : 0.5;
}

async function playTurn() {
    if (autoPassTimer) { clearTimeout(autoPassTimer); autoPassTimer = null; }
    stopCountdown();
    
    const indices = Array.from(selectedIndices).sort((a, b) => a - b);
    if (indices.length === 0) return;
    
    // 播放出牌动画
    const selectedCards = document.querySelectorAll('#my-hand .card.selected');
    selectedCards.forEach(card => animateCardToCenter(card));
    
    const res = await fetch('/api/play', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ card_indices: indices })
    });
    const data = await res.json();
    if (data.error) {
        alert(data.error);
    } else {
        // 检查特殊牌型
        if (data.last_play) {
            checkSpecialPlay(data.last_play);
            if (Object.keys(data.last_play)[0] === 'Bomb') {
                showBombEffect();
            }
        }
        
        currentState = data;
        selectedIndices.clear();
        playableIndices = [];
        document.getElementById('play-type-hint').innerText = '';
        
        // 检查游戏结束
        if (data.game_over) {
            const isWin = data.result.winner === 0;
            showVictoryEffect(isWin);
            updateWinStreak(isWin);
            checkAchievements(data.result);
        }
        
        render();
        if (!data.game_over && data.current_player !== 0) {
            setTimeout(playBot, 600);
        }
    }
}

async function passTurn() {
    if (autoPassTimer) { clearTimeout(autoPassTimer); autoPassTimer = null; }
    stopCountdown();
    selectedIndices.clear();
    
    const res = await fetch('/api/play', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ card_indices: [] })
    });
    const data = await res.json();
    if (data.error) {
        alert(data.error);
    } else {
        currentState = data;
        playableIndices = [];
        render();
        if (!data.game_over && data.current_player !== 0) {
            setTimeout(playBot, 600);
        }
    }
}

function setStrategy() {
    const val = document.getElementById('strategy-dropdown').value;
    isAutoMode = (val !== 'manual');
    
    fetch('/api/set_strategy', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({ strategy: val })
    });
    
    // 如果正在我的回合且切换到托管，立即自动出牌
    if (isAutoMode && currentState && !currentState.game_over && currentState.current_player === 0) {
        handleMyTurn();
    }
}

function render() {
    if (!currentState) return;
    
    const statusDiv = document.getElementById('status-text');
    if (currentState.game_over) {
        const winner = currentState.result.winner;
        if (winner === 0) {
            statusDiv.innerHTML = `🎉 <span style="color:#2ecc71">你赢了！</span> 收益: <b>+${currentState.result.player_payoffs[0]}</b>`;
        } else {
            statusDiv.innerHTML = `💀 P${winner} 赢了！你输了: <b>${currentState.result.player_payoffs[0]}</b>`;
        }
        document.getElementById('btn-start').style.display = 'block';
        document.getElementById('btn-start').innerText = '再来一局';
        document.getElementById('game-controls').style.display = 'none';
    } else {
        const isMyTurn = currentState.current_player === 0;
        if (mustPass && isMyTurn && !isAutoMode) {
            statusDiv.innerHTML = `⏳ <span style="color:#e74c3c">要不起！</span> 3秒后自动不出`;
        } else {
            statusDiv.innerText = isMyTurn ? (isAutoMode ? "🤖 托管中..." : "👉 你的回合") : `等待 P${currentState.current_player} 出牌...`;
        }
        
        const canPass = currentState.last_play != null;
        document.querySelector('.btn-pass').disabled = !canPass;
        document.querySelector('.btn-pass').style.opacity = canPass ? 1 : 0.5;
        updatePlayButton(false);
    }
    
    document.getElementById('bomb-info').innerText = `💣 炸弹: ${currentState.bomb_count}`;

    // 玩家0余额
    document.getElementById('my-balance').innerText = `💰 ${balances[0] >= 0 ? '+' : ''}${balances[0]}`;

    // 其他玩家
    for (let i = 1; i <= 3; i++) {
        const el = document.getElementById(`player-${i}`);
        if (i >= currentState.player_count) {
            el.style.display = 'none';
            continue;
        }
        el.style.display = 'flex';
        const count = currentState.hands[i].cards.length;
        
        // 牌背显示
        const cardBackDiv = el.querySelector('.card-backs');
        if (cardBackDiv) {
            cardBackDiv.innerHTML = '';
            for (let j = 0; j < Math.min(count, 8); j++) {
                const back = document.createElement('div');
                back.className = 'card-back-mini';
                cardBackDiv.appendChild(back);
            }
            if (count > 8) {
                const more = document.createElement('span');
                more.className = 'more-cards';
                more.innerText = `+${count - 8}`;
                cardBackDiv.appendChild(more);
            }
        }
        el.querySelector('.card-back-count').innerText = `${count} 张`;
        
        // 余额
        let balLabel = el.querySelector('.balance-label');
        if (!balLabel) {
            balLabel = document.createElement('div');
            balLabel.className = 'balance-label';
            el.appendChild(balLabel);
        }
        const bal = balances[i] || 0;
        balLabel.innerText = `💰 ${bal >= 0 ? '+' : ''}${bal}`;
        balLabel.style.color = bal >= 0 ? '#2ecc71' : '#e74c3c';
        
        const strategyName = botStrategies[i] || '';
        if (currentState.banker === i) {
            el.querySelector('.avatar').style.border = "3px solid gold";
            el.querySelector('.avatar').innerText = `P${i} (庄)`;
        } else {
            el.querySelector('.avatar').style.border = "3px solid #bdc3c7";
            el.querySelector('.avatar').innerText = `P${i}`;
        }
        
        let stratLabel = el.querySelector('.strategy-label');
        if (!stratLabel) {
            stratLabel = document.createElement('div');
            stratLabel.className = 'strategy-label';
            el.appendChild(stratLabel);
        }
        stratLabel.innerText = strategyName;
        
        if (currentState.current_player === i) {
            el.querySelector('.avatar').style.background = "#f1c40f";
        } else {
            el.querySelector('.avatar').style.background = "#ecf0f1";
        }
    }

    // 自己手牌 (从小到大排序)
    const myHandDiv = document.getElementById('my-hand');
    myHandDiv.innerHTML = '';
    const myCards = currentState.hands[0].cards;
    const mappedCards = myCards.map((c, i) => ({...c, originalIndex: i}));
    
    // 从小到大排序 (左边小，右边大)
    mappedCards.sort((a, b) => {
        const rankA = getRankVal(a.rank);
        const rankB = getRankVal(b.rank);
        if (rankA !== rankB) return rankA - rankB;
        return a.suit - b.suit;
    });

    mappedCards.forEach(c => {
        const cardEl = createCardEl(c);
        const isPlayable = playableIndices.includes(c.originalIndex);
        if (isPlayable) {
            cardEl.classList.add('playable');
        }
        cardEl.onclick = () => {
            toggleSelect(cardEl, c.originalIndex);
            validateSelection();
        };
        if (selectedIndices.has(c.originalIndex)) {
            cardEl.classList.add('selected');
        }
        myHandDiv.appendChild(cardEl);
    });

    // 上次出牌
    const centerDiv = document.getElementById('last-played-cards');
    centerDiv.innerHTML = '';
    if (currentState.last_play) {
        renderPlayType(centerDiv, currentState.last_play);
    }
}

function getRankVal(rankName) {
    const map = {
        'Three': 0, 'Four': 1, 'Five': 2, 'Six': 3, 'Seven': 4, 'Eight': 5, 'Nine': 6, 'Ten': 7,
        'Jack': 8, 'Queen': 9, 'King': 10, 'Ace': 11, 'Two': 12, 'JokerSmall': 13, 'JokerBig': 14
    };
    return map[rankName];
}

function createCardEl(card, isSmall=false) {
    const el = document.createElement('div');
    const isRed = card.suit === 1 || card.suit === 3 || card.rank === 'JokerBig';
    el.className = 'card ' + (isSmall ? 'played-card' : '') + (isRed ? ' red' : ' black');
    
    const rankStr = rankToChar(card.rank);
    let suitStr = '';
    if (card.rank !== 'JokerSmall' && card.rank !== 'JokerBig') {
        suitStr = SUITS[card.suit];
    }
    
    el.innerHTML = `
        <div class="card-rank">${rankStr}</div>
        <div class="card-suit">${suitStr}</div>
        <div class="card-center">${suitStr || rankStr}</div>
    `;
    return el;
}

function toggleSelect(el, index) {
    if (selectedIndices.has(index)) {
        selectedIndices.delete(index);
        el.classList.remove('selected');
    } else {
        selectedIndices.add(index);
        el.classList.add('selected');
    }
}

function rankToChar(rankName) {
    const map = {
        'Three': '3', 'Four': '4', 'Five': '5', 'Six': '6', 'Seven': '7', 'Eight': '8', 'Nine': '9', 'Ten': '10',
        'Jack': 'J', 'Queen': 'Q', 'King': 'K', 'Ace': 'A', 'Two': '2', 'JokerSmall': 'w', 'JokerBig': 'W'
    };
    return map[rankName] || rankName;
}

function renderPlayType(container, playType) {
    const key = Object.keys(playType)[0];
    const val = playType[key];
    
    if (key === 'Single') {
        createAndAppend(container, val);
    } else if (key === 'Pair') {
        createAndAppend(container, val);
        createAndAppend(container, val);
    } else if (key === 'Bomb') {
        const r = val[0], c = val[1];
        for(let i=0; i<c; i++) createAndAppend(container, r);
    } else if (key === 'Straight') {
        const startRank = val[0], len = val[1];
        let idx = getRankVal(startRank);
        const idxToName = ['Three','Four','Five','Six','Seven','Eight','Nine','Ten','Jack','Queen','King','Ace','Two'];
        for(let i=0; i<len; i++) createAndAppend(container, idxToName[idx+i]);
    }
}

function createAndAppend(container, rankName) {
    const card = { rank: rankName, suit: 0 };
    container.appendChild(createCardEl(card, true));
}

// ==================== 键盘快捷键 ====================
document.addEventListener('keydown', (e) => {
    // 只在游戏界面生效
    if (document.getElementById('game-container').style.display === 'none') return;
    if (!currentState || currentState.game_over) return;
    if (currentState.current_player !== 0) return;
    
    switch(e.key) {
        case ' ':  // 空格 = 出牌
        case 'Enter':
            e.preventDefault();
            if (!document.querySelector('.btn-play').disabled) {
                playTurn();
            }
            break;
        case 'Escape':  // ESC = 不出
        case 'p':
        case 'P':
            e.preventDefault();
            if (!document.querySelector('.btn-pass').disabled) {
                passTurn();
            }
            break;
        case 'h':  // H = 提示
        case 'H':
            e.preventDefault();
            hintPlay();
            break;
        case 'c':  // C = 清除选择
        case 'C':
            e.preventDefault();
            selectedIndices.clear();
            document.getElementById('play-type-hint').innerText = '';
            updatePlayButton(false);
            render();
            break;
    }
});

// 初始化：聚焦密码框
document.addEventListener('DOMContentLoaded', () => {
    const accessInput = document.getElementById('access-code');
    if (accessInput) accessInput.focus();
});
