<?php
declare(strict_types=1);

/**
 * Huvaxstra Arcade Pro — Hardened Zero-Dependency PHP + SQLite Backend
 * Aligned with OWASP Top 10 (2021):
 *   A01 Broken Access Control  -> session auth, CSRF tokens, same-origin checks, session rotation
 *   A02 Cryptographic Failures -> Argon2id/Bcrypt, CSPRNG SHA-256 hashed tokens, HttpOnly+SameSite=Strict+Secure
 *   A03 Injection              -> PDO prepared statements (emulate=false), strict validation/allowlists
 *   A04 Insecure Design        -> SQLite sliding-window rate limiting, password strength policy, 16KB body cap
 *   A05 Misconfiguration       -> Strict security headers, no error/path leakage, method enforcement
 *   A06 Vulnerable Components  -> Zero third-party dependencies
 *   A07 Auth Failures          -> Dummy password_verify (anti-enumeration), password change, logout-all
 *   A09 Security Logging       -> Privacy-safe security_events audit log (hashed IP, no secrets)
 */

@ini_set('display_errors', '0');
@ini_set('log_errors', '1');
error_reporting(E_ALL);

header('Content-Type: application/json; charset=utf-8');
header('X-Content-Type-Options: nosniff');
header('X-Frame-Options: DENY');
header('Referrer-Policy: no-referrer');
header("Content-Security-Policy: default-src 'none'; frame-ancestors 'none'");
header('Permissions-Policy: geolocation=(), camera=(), microphone=()');
header('Cache-Control: no-store');

const MAX_BODY_BYTES = 16384;
const SESSION_TTL = 7 * 86400; // 7 days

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

function is_https(): bool {
    return (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off')
        || (($_SERVER['HTTP_X_FORWARDED_PROTO'] ?? '') === 'https');
}

function client_ip_hash(): string {
    $ip = $_SERVER['REMOTE_ADDR'] ?? 'unknown';
    return substr(hash('sha256', 'huvax-ip:' . $ip), 0, 24);
}

function password_algo(): string|int {
    return defined('PASSWORD_ARGON2ID') ? PASSWORD_ARGON2ID : PASSWORD_BCRYPT;
}

function password_opts(): array {
    return defined('PASSWORD_ARGON2ID')
        ? ['memory_cost' => 32768, 'time_cost' => 3, 'threads' => 1]
        : ['cost' => 12];
}

function validate_password_strength(string $password): ?string {
    $len = strlen($password);
    if ($len < 8 || $len > 128) {
        return 'رمز عبور باید بین ۸ تا ۱۲۸ کاراکتر باشد.';
    }
    if (!preg_match('/[A-Za-z]/', $password) || !preg_match('/\d/', $password)) {
        return 'رمز عبور باید حداقل شامل یک حرف انگلیسی و یک عدد باشد.';
    }
    $weak = ['password1', 'password123', '12345678', 'qwerty123', 'admin123', 'iloveyou1', 'letmein1', 'abc12345'];
    if (in_array(strtolower($password), $weak, true)) {
        return 'این رمز عبور خیلی رایج و ناامن است.';
    }
    return null;
}

function read_json_body(): array {
    $cl = (int)($_SERVER['CONTENT_LENGTH'] ?? 0);
    if ($cl > MAX_BODY_BYTES) {
        respond(['ok' => false, 'error' => 'Request payload too large.'], 413);
    }
    $raw = file_get_contents('php://input', false, null, 0, MAX_BODY_BYTES + 1);
    if ($raw === false || $raw === '') {
        return [];
    }
    if (strlen($raw) > MAX_BODY_BYTES) {
        respond(['ok' => false, 'error' => 'Request payload too large.'], 413);
    }
    $decoded = json_decode($raw, true);
    if (!is_array($decoded)) {
        respond(['ok' => false, 'error' => 'Invalid JSON body.'], 400);
    }
    return $decoded;
}

function set_session_cookie(string $token, int $expires): void {
    setcookie('huvax_arcade_sid', $token, [
        'expires' => $expires,
        'path' => '/',
        'secure' => is_https(),
        'httponly' => true,
        'samesite' => 'Strict',
    ]);
}

function ensure_csrf_cookie(): string {
    $existing = (string)($_COOKIE['huvax_csrf'] ?? '');
    if (preg_match('/^[a-f0-9]{64}$/', $existing)) {
        return $existing;
    }
    $tok = bin2hex(random_bytes(32));
    setcookie('huvax_csrf', $tok, [
        'expires' => time() + SESSION_TTL,
        'path' => '/',
        'secure' => is_https(),
        'httponly' => false, // Double-submit token read by same-origin JS
        'samesite' => 'Strict',
    ]);
    return $tok;
}

function verify_same_origin(): bool {
    $host = strtolower($_SERVER['HTTP_HOST'] ?? '');
    if ($host === '') {
        return true;
    }
    $origin = (string)($_SERVER['HTTP_ORIGIN'] ?? '');
    if ($origin !== '') {
        $oh = strtolower((string)(parse_url($origin, PHP_URL_HOST) ?? ''));
        $op = parse_url($origin, PHP_URL_PORT);
        $originHost = $op ? "{$oh}:{$op}" : $oh;
        return hash_equals($host, $originHost);
    }
    $referer = (string)($_SERVER['HTTP_REFERER'] ?? '');
    if ($referer !== '') {
        $rh = strtolower((string)(parse_url($referer, PHP_URL_HOST) ?? ''));
        $rp = parse_url($referer, PHP_URL_PORT);
        $refHost = $rp ? "{$rh}:{$rp}" : $rh;
        return hash_equals($host, $refHost);
    }
    return true;
}

function verify_csrf(PDO $pdo): void {
    if (!verify_same_origin()) {
        log_event($pdo, null, 'origin_reject', 'cross-origin post blocked');
        respond(['ok' => false, 'error' => 'Cross-origin request rejected.'], 403);
    }
    $cookieTok = (string)($_COOKIE['huvax_csrf'] ?? '');
    $headerTok = (string)($_SERVER['HTTP_X_CSRF_TOKEN'] ?? '');
    if ($cookieTok === '' || $headerTok === '' || !hash_equals($cookieTok, $headerTok)) {
        log_event($pdo, null, 'csrf_fail', 'invalid csrf token');
        respond(['ok' => false, 'error' => 'درخواست نامعتبر است (CSRF). صفحه را رفرش کنید.'], 403);
    }
}

function require_method(string $expected): void {
    if (($_SERVER['REQUEST_METHOD'] ?? 'GET') !== $expected) {
        header('Allow: ' . $expected);
        respond(['ok' => false, 'error' => 'Method not allowed.'], 405);
    }
}

function clean_game_file(string $name): string {
    $base = basename(trim($name));
    if ($base === '' || strlen($base) > 200 || str_contains($base, "\0")) {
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
        PDO::ATTR_EMULATE_PREPARES => false,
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
            ip_hash TEXT NOT NULL DEFAULT "",
            created_at INTEGER NOT NULL DEFAULT 0,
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
        CREATE TABLE IF NOT EXISTS rate_limits (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bucket TEXT NOT NULL,
            created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS security_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER,
            event TEXT NOT NULL,
            detail TEXT NOT NULL DEFAULT "",
            ip_hash TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE SET NULL
        );
        CREATE INDEX IF NOT EXISTS idx_history_user ON play_history(user_id, played_at DESC);
        CREATE INDEX IF NOT EXISTS idx_scores_game ON scores(game_file, score DESC);
        CREATE INDEX IF NOT EXISTS idx_scores_user ON scores(user_id, score DESC);
        CREATE INDEX IF NOT EXISTS idx_rate_bucket ON rate_limits(bucket, created_at);
        CREATE INDEX IF NOT EXISTS idx_sec_user ON security_events(user_id, created_at DESC);
    ');

    // Safe migration for pre-hardening sessions table
    $sessCols = array_column($pdo->query('PRAGMA table_info(sessions)')->fetchAll(), 'name');
    if (!in_array('ip_hash', $sessCols, true)) {
        $pdo->exec('ALTER TABLE sessions ADD COLUMN ip_hash TEXT NOT NULL DEFAULT ""');
    }
    if (!in_array('created_at', $sessCols, true)) {
        $pdo->exec('ALTER TABLE sessions ADD COLUMN created_at INTEGER NOT NULL DEFAULT 0');
    }
} catch (Throwable $e) {
    error_log('Arcade DB error: ' . $e->getMessage());
    respond(['ok' => false, 'error' => 'Database unavailable.'], 500);
}

// Occasional cleanup of expired sessions & stale rate-limit records
if (random_int(1, 20) === 1) {
    $now = time();
    $pdo->prepare('DELETE FROM sessions WHERE expires_at < ?')->execute([$now]);
    $pdo->prepare('DELETE FROM rate_limits WHERE created_at < ?')->execute([$now - 7200]);
}

function log_event(PDO $pdo, ?int $userId, string $event, string $detail = ''): void {
    try {
        $pdo->prepare('INSERT INTO security_events (user_id, event, detail, ip_hash, created_at) VALUES (?, ?, ?, ?, ?)')
            ->execute([$userId, mb_substr($event, 0, 40), mb_substr($detail, 0, 120), client_ip_hash(), time()]);
    } catch (Throwable $e) {
        // Do not block primary flow on audit write failure
    }
}

function check_rate_limit(PDO $pdo, string $bucket, int $maxHits, int $windowSec): bool {
    $since = time() - $windowSec;
    $stmt = $pdo->prepare('SELECT COUNT(*) FROM rate_limits WHERE bucket = ? AND created_at > ?');
    $stmt->execute([$bucket, $since]);
    return ((int)$stmt->fetchColumn()) < $maxHits;
}

function hit_rate_limit(PDO $pdo, string $bucket): void {
    $pdo->prepare('INSERT INTO rate_limits (bucket, created_at) VALUES (?, ?)')->execute([$bucket, time()]);
}

function clear_rate_limit(PDO $pdo, string $bucket): void {
    $pdo->prepare('DELETE FROM rate_limits WHERE bucket = ?')->execute([$bucket]);
}

function current_user(PDO $pdo): ?array {
    $token = (string)($_COOKIE['huvax_arcade_sid'] ?? '');
    if ($token === '' || !preg_match('/^[a-f0-9]{64}$/', $token)) {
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
        respond(['ok' => false, 'error' => 'لطفاً ابتدا وارد حساب کاربری شوید.'], 401);
    }
    return $user;
}

function create_session(PDO $pdo, int $userId, bool $rotateCurrent = true): void {
    if ($rotateCurrent) {
        $old = (string)($_COOKIE['huvax_arcade_sid'] ?? '');
        if ($old !== '' && preg_match('/^[a-f0-9]{64}$/', $old)) {
            $pdo->prepare('DELETE FROM sessions WHERE token_hash = ?')->execute([hash('sha256', $old)]);
        }
    }
    $token = bin2hex(random_bytes(32));
    $hash = hash('sha256', $token);
    $now = time();
    $expires = $now + SESSION_TTL;
    $pdo->prepare('INSERT INTO sessions (token_hash, user_id, ip_hash, created_at, expires_at) VALUES (?, ?, ?, ?, ?)')
        ->execute([$hash, $userId, client_ip_hash(), $now, $expires]);
    set_session_cookie($token, $expires);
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

    $devStmt = $pdo->prepare('SELECT COUNT(*) FROM sessions WHERE user_id = ? AND expires_at > ?');
    $devStmt->execute([$uid, time()]);
    $activeSessions = (int)$devStmt->fetchColumn();

    $evStmt = $pdo->prepare('SELECT event, detail, created_at FROM security_events WHERE user_id = ? ORDER BY created_at DESC LIMIT 8');
    $evStmt->execute([$uid]);
    $events = $evStmt->fetchAll();

    return [
        'id' => $uid,
        'username' => $user['username'],
        'display_name' => $user['display_name'],
        'created_at' => (int)$user['created_at'],
        'favorites' => $favs,
        'active_sessions' => $activeSessions,
        'security_events' => $events,
        'stats' => [
            'sessions' => (int)$stats['sessions'],
            'unique_games' => (int)$stats['unique_games'],
            'total_seconds' => (int)$stats['total_seconds'],
            'scored_games' => (int)$sStats['scored_games'],
            'total_best_score' => (int)$sStats['total_best'],
        ],
    ];
}

// Dummy hash for constant-time login checks when user doesn't exist (prevents user enumeration)
$DUMMY_HASH = password_hash('dummy-timing-shield-98421', password_algo(), password_opts());

$action = (string)($_GET['action'] ?? '');
$csrf = ensure_csrf_cookie();

if ($action === 'me') {
    require_method('GET');
    $user = current_user($pdo);
    respond(['ok' => true, 'csrf' => $csrf, 'user' => $user ? user_payload($pdo, $user) : null]);
}

if ($action === 'register') {
    require_method('POST');
    verify_csrf($pdo);
    $ipBucket = 'reg:' . client_ip_hash();
    if (!check_rate_limit($pdo, $ipBucket, 5, 3600)) {
        log_event($pdo, null, 'rate_limited', 'register limit reached');
        header('Retry-After: 900');
        respond(['ok' => false, 'error' => 'تعداد تلاش‌های ثبت‌نام بیش از حد است. لطفاً کمی بعد دوباره امتحان کنید.'], 429);
    }

    $in = read_json_body();
    $username = trim((string)($in['username'] ?? ''));
    $display = trim(strip_tags((string)($in['display_name'] ?? '')));
    $password = (string)($in['password'] ?? '');

    if (!preg_match('/^[a-zA-Z0-9_.-]{3,24}$/', $username)) {
        respond(['ok' => false, 'error' => 'نام کاربری باید ۳ تا ۲۴ کاراکتر انگلیسی، عدد یا _ . - باشد.'], 400);
    }
    $pwErr = validate_password_strength($password);
    if ($pwErr !== null) {
        respond(['ok' => false, 'error' => $pwErr], 400);
    }
    if ($display === '') {
        $display = $username;
    }
    $display = mb_substr($display, 0, 32);

    $check = $pdo->prepare('SELECT id FROM users WHERE username = ?');
    $check->execute([$username]);
    if ($check->fetch()) {
        hit_rate_limit($pdo, $ipBucket);
        respond(['ok' => false, 'error' => 'این نام کاربری قبلاً انتخاب شده است.'], 409);
    }

    $hash = password_hash($password, password_algo(), password_opts());
    $now = time();
    $pdo->prepare('INSERT INTO users (username, display_name, password_hash, created_at) VALUES (?, ?, ?, ?)')
        ->execute([$username, $display, $hash, $now]);
    $uid = (int)$pdo->lastInsertId();
    hit_rate_limit($pdo, $ipBucket);
    create_session($pdo, $uid, true);
    log_event($pdo, $uid, 'register', 'account created');

    $user = ['id' => $uid, 'username' => $username, 'display_name' => $display, 'created_at' => $now];
    respond(['ok' => true, 'csrf' => $csrf, 'user' => user_payload($pdo, $user)], 201);
}

if ($action === 'login') {
    require_method('POST');
    verify_csrf($pdo);
    $in = read_json_body();
    $username = trim((string)($in['username'] ?? ''));
    $password = (string)($in['password'] ?? '');

    $rlBucket = 'login:' . client_ip_hash() . ':' . strtolower($username);
    $ipBucket = 'login_ip:' . client_ip_hash();
    if (!check_rate_limit($pdo, $rlBucket, 8, 900) || !check_rate_limit($pdo, $ipBucket, 20, 900)) {
        log_event($pdo, null, 'rate_limited', 'login brute-force guard');
        header('Retry-After: 900');
        respond(['ok' => false, 'error' => 'تعداد تلاش‌های ناموفق بیش از حد مجاز است. ۱۵ دقیقه بعد دوباره امتحان کنید.'], 429);
    }

    $stmt = $pdo->prepare('SELECT id, username, display_name, password_hash, created_at FROM users WHERE username = ?');
    $stmt->execute([$username]);
    $row = $stmt->fetch();

    $hashToCheck = $row ? (string)$row['password_hash'] : $DUMMY_HASH;
    $valid = password_verify($password, $hashToCheck);

    if (!$row || !$valid) {
        hit_rate_limit($pdo, $rlBucket);
        hit_rate_limit($pdo, $ipBucket);
        log_event($pdo, $row ? (int)$row['id'] : null, 'login_fail', 'invalid credentials');
        respond(['ok' => false, 'error' => 'نام کاربری یا رمز عبور نامعتبر است.'], 401);
    }

    // Transparently upgrade password hash if algorithm/cost changed
    if (password_needs_rehash((string)$row['password_hash'], password_algo(), password_opts())) {
        $newHash = password_hash($password, password_algo(), password_opts());
        $pdo->prepare('UPDATE users SET password_hash = ? WHERE id = ?')->execute([$newHash, (int)$row['id']]);
    }

    clear_rate_limit($pdo, $rlBucket);
    create_session($pdo, (int)$row['id'], true);
    log_event($pdo, (int)$row['id'], 'login_ok', 'signed in');
    respond(['ok' => true, 'csrf' => $csrf, 'user' => user_payload($pdo, $row)]);
}

if ($action === 'change_password') {
    require_method('POST');
    verify_csrf($pdo);
    $user = require_auth($pdo);
    $uid = (int)$user['id'];

    $rlBucket = 'pwchg:' . $uid;
    if (!check_rate_limit($pdo, $rlBucket, 5, 900)) {
        respond(['ok' => false, 'error' => 'تلاش‌های تغییر رمز بیش از حد است. کمی بعد دوباره امتحان کنید.'], 429);
    }

    $in = read_json_body();
    $cur = (string)($in['current_password'] ?? '');
    $next = (string)($in['new_password'] ?? '');

    $stmt = $pdo->prepare('SELECT password_hash FROM users WHERE id = ?');
    $stmt->execute([$uid]);
    $stored = (string)($stmt->fetchColumn() ?: '');
    if (!password_verify($cur, $stored)) {
        hit_rate_limit($pdo, $rlBucket);
        log_event($pdo, $uid, 'pwchg_fail', 'wrong current password');
        respond(['ok' => false, 'error' => 'رمز عبور فعلی اشتباه است.'], 401);
    }
    $pwErr = validate_password_strength($next);
    if ($pwErr !== null) {
        respond(['ok' => false, 'error' => $pwErr], 400);
    }

    $newHash = password_hash($next, password_algo(), password_opts());
    $pdo->prepare('UPDATE users SET password_hash = ? WHERE id = ?')->execute([$newHash, $uid]);
    // Revoke ALL other active sessions and rotate current session
    $pdo->prepare('DELETE FROM sessions WHERE user_id = ?')->execute([$uid]);
    create_session($pdo, $uid, false);
    clear_rate_limit($pdo, $rlBucket);
    log_event($pdo, $uid, 'password_change', 'password updated & sessions rotated');
    respond(['ok' => true, 'csrf' => $csrf, 'user' => user_payload($pdo, $user)]);
}

if ($action === 'logout') {
    require_method('POST');
    verify_csrf($pdo);
    $user = current_user($pdo);
    $token = (string)($_COOKIE['huvax_arcade_sid'] ?? '');
    if ($token !== '' && preg_match('/^[a-f0-9]{64}$/', $token)) {
        $pdo->prepare('DELETE FROM sessions WHERE token_hash = ?')->execute([hash('sha256', $token)]);
    }
    if ($user) {
        log_event($pdo, (int)$user['id'], 'logout', 'signed out');
    }
    set_session_cookie('', time() - 3600);
    respond(['ok' => true]);
}

if ($action === 'logout_all') {
    require_method('POST');
    verify_csrf($pdo);
    $user = require_auth($pdo);
    $uid = (int)$user['id'];
    $pdo->prepare('DELETE FROM sessions WHERE user_id = ?')->execute([$uid]);
    log_event($pdo, $uid, 'logout_all', 'all device sessions revoked');
    set_session_cookie('', time() - 3600);
    respond(['ok' => true]);
}

if ($action === 'toggle_favorite') {
    require_method('POST');
    verify_csrf($pdo);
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

if ($action === 'log_play') {
    require_method('POST');
    verify_csrf($pdo);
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

if ($action === 'submit_score') {
    require_method('POST');
    verify_csrf($pdo);
    $user = require_auth($pdo);
    $uid = (int)$user['id'];

    $rlBucket = 'score:' . $uid;
    if (!check_rate_limit($pdo, $rlBucket, 30, 300)) {
        respond(['ok' => false, 'error' => 'سرعت ثبت امتیاز بیش از حد مجاز است.'], 429);
    }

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
    hit_rate_limit($pdo, $rlBucket);
    $pdo->prepare('INSERT INTO scores (user_id, game_file, game_title, score, note, created_at) VALUES (?, ?, ?, ?, ?, ?)')
        ->execute([$uid, $file, $title, $score, $note, time()]);
    respond(['ok' => true, 'user' => user_payload($pdo, $user)]);
}

if ($action === 'leaderboard') {
    require_method('GET');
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
    require_method('GET');
    $reqUser = trim((string)($_GET['user'] ?? ''));
    if ($reqUser !== '') {
        if (!preg_match('/^[a-zA-Z0-9_.-]{3,24}$/', $reqUser)) {
            respond(['ok' => false, 'error' => 'Invalid username.'], 400);
        }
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
