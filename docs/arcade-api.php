<?php
declare(strict_types=1);

/**
 * Huvaxstra Arcade Pro — Zero-dependency PHP + SQLite Backend
 * Features: Auth (bcrypt + hashed HttpOnly sessions), Favorites, Play History,
 *           Score Submissions, Global & Per-Game Leaderboards.
 *
 * Security notes:
 * - Store DB inside a non-web-accessible directory when possible, or block
 *   `/.arcade_data/` in Nginx/Apache (an .htaccess deny file is created automatically).
 * - Requires PHP 8.0+ with pdo_sqlite enabled.
 */

header('Content-Type: application/json; charset=utf-8');
header('X-Content-Type-Options: nosniff');
header('Cache-Control: no-store');

// Optional override via env var HUVAX_ARCADE_DB
$envDb = getenv('HUVAX_ARCADE_DB');
$dataDir = $envDb ? dirname($envDb) : (__DIR__ . '/.arcade_data');
$dbPath = $envDb ?: ($dataDir . '/arcade.sqlite');

if (!is_dir($dataDir)) {
    @mkdir($dataDir, 0700, true);
}
$htPath = $dataDir . '/.htaccess';
if (!file_exists($htPath)) {
    @file_put_contents($htPath, "Require all denied\nDeny from all\n");
}

function respond(array $payload, int $status = 200): never {
    http_response_code($status);
    echo json_encode($payload, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
    exit;
}

function read_json_body(): array {
    $raw = file_get_contents('php://input');
    if (!$raw) {
        return [];
    }
    $decoded = json_decode($raw, true);
    return is_array($decoded) ? $decoded : [];
}

function is_https(): bool {
    return (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off')
        || (($_SERVER['HTTP_X_FORWARDED_PROTO'] ?? '') === 'https');
}

function set_session_cookie(string $token, int $expires): void {
    setcookie('huvax_arcade_sid', $token, [
        'expires' => $expires,
        'path' => '/',
        'secure' => is_https(),
        'httponly' => true,
        'samesite' => 'Lax',
    ]);
}

function clean_game_file(string $name): string {
    $base = basename(trim($name));
    if ($base === '' || strlen($base) > 200) {
        return '';
    }
    return $base;
}

function clean_title(string $title, string $fallback): string {
    $t = trim(strip_tags($title));
    if ($t === '') {
        $t = pathinfo($fallback, PATHINFO_FILENAME);
    }
    return mb_substr($t, 0, 140);
}

try {
    $pdo = new PDO('sqlite:' . $dbPath, null, null, [
        PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
        PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
    ]);
    $pdo->exec('PRAGMA journal_mode = WAL;');
    $pdo->exec('PRAGMA foreign_keys = ON;');
    @chmod($dbPath, 0600);

    $pdo->exec('
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE COLLATE NOCASE,
            display_name TEXT NOT NULL,
            password_hash TEXT NOT NULL,
            created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS sessions (
            token_hash TEXT PRIMARY KEY,
            user_id INTEGER NOT NULL,
            expires_at INTEGER NOT NULL,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS favorites (
            user_id INTEGER NOT NULL,
            game_file TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            PRIMARY KEY(user_id, game_file),
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS play_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            game_file TEXT NOT NULL,
            game_title TEXT NOT NULL,
            duration_sec INTEGER NOT NULL DEFAULT 0,
            played_at INTEGER NOT NULL,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS scores (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            game_file TEXT NOT NULL,
            game_title TEXT NOT NULL,
            score INTEGER NOT NULL,
            note TEXT NOT NULL DEFAULT "",
            created_at INTEGER NOT NULL,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_history_user ON play_history(user_id, played_at DESC);
        CREATE INDEX IF NOT EXISTS idx_scores_game ON scores(game_file, score DESC);
        CREATE INDEX IF NOT EXISTS idx_scores_user ON scores(user_id, score DESC);
    ');
} catch (Throwable $e) {
    respond(['ok' => false, 'error' => 'Database unavailable (check pdo_sqlite and folder permissions).'], 500);
}

// Cleanup expired sessions occasionally
if (random_int(1, 25) === 1) {
    $pdo->prepare('DELETE FROM sessions WHERE expires_at < ?')->execute([time()]);
}

function current_user(PDO $pdo): ?array {
    $token = $_COOKIE['huvax_arcade_sid'] ?? '';
    if ($token === '' || strlen($token) < 32) {
        return null;
    }
    $hash = hash('sha256', $token);
    $stmt = $pdo->prepare('
        SELECT u.id, u.username, u.display_name, u.created_at
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = ? AND s.expires_at > ?
    ');
    $stmt->execute([$hash, time()]);
    $user = $stmt->fetch();
    return $user ?: null;
}

function require_auth(PDO $pdo): array {
    $user = current_user($pdo);
    if (!$user) {
        respond(['ok' => false, 'error' => 'Authentication required.'], 401);
    }
    return $user;
}

function user_payload(PDO $pdo, array $user): array {
    $uid = (int)$user['id'];
    $favStmt = $pdo->prepare('SELECT game_file FROM favorites WHERE user_id = ? ORDER BY created_at DESC');
    $favStmt->execute([$uid]);
    $favs = array_column($favStmt->fetchAll(), 'game_file');

    $statStmt = $pdo->prepare('
        SELECT
            COUNT(*) AS sessions,
            COUNT(DISTINCT game_file) AS unique_games,
            COALESCE(SUM(duration_sec), 0) AS total_seconds
        FROM play_history
        WHERE user_id = ?
    ');
    $statStmt->execute([$uid]);
    $stats = $statStmt->fetch() ?: ['sessions' => 0, 'unique_games' => 0, 'total_seconds' => 0];

    $scoreStmt = $pdo->prepare('
        SELECT COALESCE(SUM(best_score), 0) AS total_best, COUNT(*) AS scored_games
        FROM (SELECT game_file, MAX(score) AS best_score FROM scores WHERE user_id = ? GROUP BY game_file)
    ');
    $scoreStmt->execute([$uid]);
    $sStats = $scoreStmt->fetch() ?: ['total_best' => 0, 'scored_games' => 0];

    return [
        'id' => $uid,
        'username' => $user['username'],
        'display_name' => $user['display_name'],
        'created_at' => (int)$user['created_at'],
        'favorites' => $favs,
        'stats' => [
            'sessions' => (int)$stats['sessions'],
            'unique_games' => (int)$stats['unique_games'],
            'total_seconds' => (int)$stats['total_seconds'],
            'scored_games' => (int)$sStats['scored_games'],
            'total_best_score' => (int)$sStats['total_best'],
        ],
    ];
}

function create_session(PDO $pdo, int $userId): void {
    $token = bin2hex(random_bytes(32));
    $hash = hash('sha256', $token);
    $expires = time() + (30 * 86400);
    $pdo->prepare('INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, ?)')->execute([$hash, $userId, $expires]);
    set_session_cookie($token, $expires);
}

$action = (string)($_GET['action'] ?? '');
$method = $_SERVER['REQUEST_METHOD'] ?? 'GET';

if ($action === 'me') {
    $user = current_user($pdo);
    respond(['ok' => true, 'user' => $user ? user_payload($pdo, $user) : null]);
}

if ($action === 'register' && $method === 'POST') {
    $in = read_json_body();
    $username = trim((string)($in['username'] ?? ''));
    $display = trim(strip_tags((string)($in['display_name'] ?? '')));
    $password = (string)($in['password'] ?? '');

    if (!preg_match('/^[a-zA-Z0-9_.-]{3,24}$/', $username)) {
        respond(['ok' => false, 'error' => 'نام کاربری باید بین ۳ تا ۲۴ کاراکتر انگلیسی، عدد یا _ . - باشد.'], 400);
    }
    if (strlen($password) < 6 || strlen($password) > 128) {
        respond(['ok' => false, 'error' => 'رمز عبور باید حداقل ۶ کاراکتر باشد.'], 400);
    }
    if ($display === '') {
        $display = $username;
    }
    $display = mb_substr($display, 0, 32);

    $check = $pdo->prepare('SELECT id FROM users WHERE username = ?');
    $check->execute([$username]);
    if ($check->fetch()) {
        respond(['ok' => false, 'error' => 'این نام کاربری قبلاً ثبت شده است.'], 409);
    }

    $hash = password_hash($password, PASSWORD_DEFAULT);
    $now = time();
    $pdo->prepare('INSERT INTO users (username, display_name, password_hash, created_at) VALUES (?, ?, ?, ?)')
        ->execute([$username, $display, $hash, $now]);
    $uid = (int)$pdo->lastInsertId();
    create_session($pdo, $uid);

    $user = ['id' => $uid, 'username' => $username, 'display_name' => $display, 'created_at' => $now];
    respond(['ok' => true, 'user' => user_payload($pdo, $user)], 201);
}

if ($action === 'login' && $method === 'POST') {
    $in = read_json_body();
    $username = trim((string)($in['username'] ?? ''));
    $password = (string)($in['password'] ?? '');

    $stmt = $pdo->prepare('SELECT id, username, display_name, password_hash, created_at FROM users WHERE username = ?');
    $stmt->execute([$username]);
    $row = $stmt->fetch();
    if (!$row || !password_verify($password, (string)$row['password_hash'])) {
        respond(['ok' => false, 'error' => 'نام کاربری یا رمز عبور اشتباه است.'], 401);
    }

    create_session($pdo, (int)$row['id']);
    respond(['ok' => true, 'user' => user_payload($pdo, $row)]);
}

if ($action === 'logout' && $method === 'POST') {
    $token = $_COOKIE['huvax_arcade_sid'] ?? '';
    if ($token !== '') {
        $pdo->prepare('DELETE FROM sessions WHERE token_hash = ?')->execute([hash('sha256', $token)]);
    }
    set_session_cookie('', time() - 3600);
    respond(['ok' => true]);
}

if ($action === 'toggle_favorite' && $method === 'POST') {
    $user = require_auth($pdo);
    $in = read_json_body();
    $file = clean_game_file((string)($in['game_file'] ?? ''));
    if ($file === '') {
        respond(['ok' => false, 'error' => 'Invalid game_file.'], 400);
    }
    $uid = (int)$user['id'];
    $chk = $pdo->prepare('SELECT 1 FROM favorites WHERE user_id = ? AND game_file = ?');
    $chk->execute([$uid, $file]);
    if ($chk->fetch()) {
        $pdo->prepare('DELETE FROM favorites WHERE user_id = ? AND game_file = ?')->execute([$uid, $file]);
        $fav = false;
    } else {
        $pdo->prepare('INSERT INTO favorites (user_id, game_file, created_at) VALUES (?, ?, ?)')->execute([$uid, $file, time()]);
        $fav = true;
    }
    respond(['ok' => true, 'favorited' => $fav, 'user' => user_payload($pdo, $user)]);
}

if ($action === 'log_play' && $method === 'POST') {
    $user = require_auth($pdo);
    $in = read_json_body();
    $file = clean_game_file((string)($in['game_file'] ?? ''));
    if ($file === '') {
        respond(['ok' => false, 'error' => 'Invalid game_file.'], 400);
    }
    $title = clean_title((string)($in['game_title'] ?? ''), $file);
    $dur = max(0, min(86400, (int)($in['duration_sec'] ?? 0)));
    $pdo->prepare('INSERT INTO play_history (user_id, game_file, game_title, duration_sec, played_at) VALUES (?, ?, ?, ?, ?)')
        ->execute([(int)$user['id'], $file, $title, $dur, time()]);
    respond(['ok' => true, 'user' => user_payload($pdo, $user)]);
}

if ($action === 'submit_score' && $method === 'POST') {
    $user = require_auth($pdo);
    $in = read_json_body();
    $file = clean_game_file((string)($in['game_file'] ?? ''));
    if ($file === '') {
        respond(['ok' => false, 'error' => 'Invalid game_file.'], 400);
    }
    $title = clean_title((string)($in['game_title'] ?? ''), $file);
    $score = (int)($in['score'] ?? -1);
    if ($score < 0 || $score > 999999999) {
        respond(['ok' => false, 'error' => 'امتیاز باید عددی بین 0 تا 999,999,999 باشد.'], 400);
    }
    $note = mb_substr(trim(strip_tags((string)($in['note'] ?? ''))), 0, 120);
    $pdo->prepare('INSERT INTO scores (user_id, game_file, game_title, score, note, created_at) VALUES (?, ?, ?, ?, ?, ?)')
        ->execute([(int)$user['id'], $file, $title, $score, $note, time()]);
    respond(['ok' => true, 'user' => user_payload($pdo, $user)]);
}

if ($action === 'leaderboard') {
    $file = clean_game_file((string)($_GET['game_file'] ?? ''));
    if ($file !== '') {
        $stmt = $pdo->prepare('
            SELECT
                u.username,
                u.display_name,
                MAX(s.score) AS best_score,
                MAX(s.created_at) AS achieved_at,
                (SELECT note FROM scores s2 WHERE s2.user_id = s.user_id AND s2.game_file = s.game_file ORDER BY s2.score DESC, s2.created_at DESC LIMIT 1) AS note
            FROM scores s
            JOIN users u ON u.id = s.user_id
            WHERE s.game_file = ?
            GROUP BY s.user_id
            ORDER BY best_score DESC, achieved_at ASC
            LIMIT 50
        ');
        $stmt->execute([$file]);
        respond(['ok' => true, 'scope' => 'game', 'game_file' => $file, 'entries' => $stmt->fetchAll()]);
    }

    $rows = $pdo->query('
        SELECT
            u.username,
            u.display_name,
            COALESCE(sc.total_best, 0) AS total_best_score,
            COALESCE(sc.scored_games, 0) AS scored_games,
            COALESCE(ph.unique_games, 0) AS unique_games,
            COALESCE(ph.sessions, 0) AS sessions,
            COALESCE(ph.total_seconds, 0) AS total_seconds
        FROM users u
        LEFT JOIN (
            SELECT user_id, SUM(best_score) AS total_best, COUNT(*) AS scored_games
            FROM (SELECT user_id, game_file, MAX(score) AS best_score FROM scores GROUP BY user_id, game_file)
            GROUP BY user_id
        ) sc ON sc.user_id = u.id
        LEFT JOIN (
            SELECT user_id, COUNT(DISTINCT game_file) AS unique_games, COUNT(*) AS sessions, SUM(duration_sec) AS total_seconds
            FROM play_history
            GROUP BY user_id
        ) ph ON ph.user_id = u.id
        ORDER BY total_best_score DESC, unique_games DESC, total_seconds DESC
        LIMIT 50
    ')->fetchAll();
    respond(['ok' => true, 'scope' => 'global', 'entries' => $rows]);
}

if ($action === 'history') {
    $reqUser = trim((string)($_GET['user'] ?? ''));
    if ($reqUser !== '') {
        $stmt = $pdo->prepare('SELECT id, username, display_name, created_at FROM users WHERE username = ?');
        $stmt->execute([$reqUser]);
        $target = $stmt->fetch();
        if (!$target) {
            respond(['ok' => false, 'error' => 'User not found.'], 404);
        }
    } else {
        $target = require_auth($pdo);
    }
    $uid = (int)$target['id'];

    $hStmt = $pdo->prepare('
        SELECT game_file, game_title, duration_sec, played_at
        FROM play_history
        WHERE user_id = ?
        ORDER BY played_at DESC
        LIMIT 40
    ');
    $hStmt->execute([$uid]);

    $sStmt = $pdo->prepare('
        SELECT game_file, game_title, MAX(score) AS best_score, MAX(created_at) AS achieved_at
        FROM scores
        WHERE user_id = ?
        GROUP BY game_file
        ORDER BY best_score DESC
        LIMIT 40
    ');
    $sStmt->execute([$uid]);

    respond([
        'ok' => true,
        'profile' => [
            'username' => $target['username'],
            'display_name' => $target['display_name'],
            'created_at' => (int)$target['created_at'],
        ],
        'history' => $hStmt->fetchAll(),
        'scores' => $sStmt->fetchAll(),
    ]);
}

respond(['ok' => false, 'error' => 'Unknown action.'], 404);
