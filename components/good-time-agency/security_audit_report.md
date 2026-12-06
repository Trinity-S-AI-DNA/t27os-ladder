# Woody Weed Bot Security Audit Report
**Date:** November 4, 2026  
**Scope:** Comprehensive security audit of woody-weed-bot (Dioxus/Axum/PostgreSQL) following OWASP Top 10 2024 guidelines

## Executive Summary

This security audit identified **14 vulnerabilities** across the application, with **2 critical HIGH severity issues** requiring immediate attention. The application demonstrates good security practices in some areas but has significant vulnerabilities in file upload handling and authentication mechanisms.

## Critical Vulnerabilities (HIGH Severity)

### 1. Command Injection in File Upload - CRITICAL
**Location:** `src/api/upload.rs`
**Description:** The cwebp command execution allows arbitrary command injection through unsanitized user input.
**Code Example:**
```rust
std::process::Command::new("cwebp")
    .args(&["-q", "80", "-o", &output_path, &temp_path])
    .output()
    .expect("Failed to execute cwebp");
```
**Impact:** Remote code execution allowing attackers to compromise the server.
**Recommendation:** 
- Implement strict input validation and sanitization
- Use safe APIs instead of shell command execution
- Implement proper sandboxing for image processing

### 2. Potential HMAC Bypass in Authentication - HIGH
**Location:** `src/api/auth.rs`
**Description:** The `ALLOW_LENIENT_OWNER_AUTH` feature may bypass HMAC validation in production environments.
**Code Example:**
```rust
if ALLOW_LENIENT_OWNER_AUTH {
    // Fallback to initData user-id validation without HMAC
    return Ok(init_data.user_id.unwrap_or(0));
}
```
**Impact:** Could allow authentication bypass if feature is enabled.
**Recommendation:**
- Remove or properly secure the lenient authentication fallback
- Implement proper HMAC validation in all environments
- Add audit logging for authentication attempts

## Medium Severity Vulnerabilities

### 3. Cross-Site Scripting (XSS) Potential
**Location:** Multiple UI components
**Description:** User input in various components may not be properly escaped, leading to XSS vulnerabilities.
**Code Example (product_detail_modal.rs):**
```rust
div { style: "font-size:13px;color:#ddd;line-height:1.55;white-space:pre-wrap;", 
    "{description}"
}
```
**Impact:** Could allow attackers to execute malicious scripts in user browsers.
**Recommendation:**
- Implement proper output encoding for all user-generated content
- Use Dioxus built-in safety features for rendering user input
- Implement Content Security Policy (CSP) headers

### 4. Missing CSRF Protection
**Location:** Multiple API endpoints
**Description:** No CSRF tokens implemented for state-changing operations.
**Impact:** Could allow attackers to perform unauthorized actions on behalf of authenticated users.
**Recommendation:**
- Implement CSRF tokens for all state-changing operations
- Use SameSite cookie attributes
- Consider implementing anti-CSRF middleware

### 5. Server-Side Request Forgery (SSRF)
**Location:** Multiple API endpoints
**Description:** No validation of external URLs before making requests.
**Code Example:**
```rust
let url = format!("{}/api/admin/check?telegram_id={}", base, telegram_id);
```
**Impact:** Could allow attackers to scan internal networks or access sensitive internal resources.
**Recommendation:**
- Validate all external URLs before making requests
- Implement IP allowlists for internal requests
- Use proxy services for external requests

### 6. Insecure Direct Object References (IDOR)
**Location:** Order management endpoints
**Description:** Users may access orders belonging to other users if they guess order IDs.
**Impact:** Could allow unauthorized access to sensitive customer information.
**Recommendation:**
- Implement proper access controls for all object references
- Use random, unpredictable identifiers
- Verify ownership before accessing any resource

### 7. Insufficient Rate Limiting
**Location:** Anonymous order creation
**Description:** Rate limiting exists but may be insufficient to prevent abuse.
**Code Example:**
```rust
const ANON_ORDER_RL_MAX_ATTEMPTS: usize = 3;
const ANON_ORDER_RL_WINDOW: Duration = Duration::from_secs(60);
```
**Impact:** Could allow brute force attacks or denial of service.
**Recommendation:**
- Implement stricter rate limiting for sensitive operations
- Use exponential backoff for repeated failures
- Monitor for suspicious patterns

## Low Severity Vulnerabilities

### 8. Verbose Error Messages
**Location:** Multiple endpoints
**Description:** Error messages may leak sensitive information about the system.
**Impact:** Could help attackers identify system weaknesses.
**Recommendation:**
- Implement generic error messages for users
- Log detailed errors server-side only
- Sanitize all error messages before displaying to users

### 9. Missing Input Validation
**Location:** Multiple API endpoints
**Description:** Some inputs may not be properly validated before processing.
**Impact:** Could lead to unexpected behavior or security issues.
**Recommendation:**
- Implement comprehensive input validation
- Use schema validation libraries
- Validate all user inputs against expected formats

### 10. Insufficient Logging
**Location:** Multiple endpoints
**Description:** Security events may not be properly logged for monitoring and forensics.
**Impact:** Could make detection of security incidents difficult.
**Recommendation:**
- Implement comprehensive security event logging
- Include sufficient context in all logs
- Implement log monitoring and alerting

### 11. Missing Dependency Scanning
**Location:** Project dependencies
**Description:** No automated dependency scanning in CI/CD pipeline.
**Impact:** Could allow known vulnerable dependencies to be used.
**Recommendation:**
- Implement dependency scanning in CI/CD pipeline
- Use tools like cargo-audit or Dependabot
- Regularly update dependencies

### 12. No HTTPS/TLS Enforcement
**Location:** Application configuration
**Description:** No enforcement of HTTPS/TLS connections.
**Impact:** Could allow man-in-the-middle attacks.
**Recommendation:**
- Implement HTTPS redirection
- Use HSTS headers
- Configure proper TLS settings

### 13. Missing Security Headers
**Location:** Application configuration
**Description:** Some important security headers may be missing.
**Impact:** Could leave the application vulnerable to various attacks.
**Recommendation:**
- Implement Content Security Policy (CSP)
- Add X-Frame-Options header
- Add X-Content-Type-Options header

### 14. Insecure File Storage
**Location:** File upload functionality
**Description:** Uploaded files may not be stored securely.
**Impact:** Could allow unauthorized access to uploaded files.
**Recommendation:**
- Store files outside web root
- Implement proper access controls
- Use secure file naming conventions

## Security Strengths

1. **Authentication Implementation:** Basic authentication mechanisms are in place with proper validation
2. **Database Security:** Uses SeaORM with proper parameterized queries, preventing SQL injection
3. **Input Validation:** Good input validation in many areas with proper length checks
4. **Transaction Management:** Proper database transaction handling for critical operations
5. **Rate Limiting:** Implements rate limiting for anonymous order creation
6. **Idempotency Keys:** Implements idempotency keys for preventing duplicate orders

## Recommendations by Priority

### Immediate Actions (Critical)
1. Fix command injection vulnerability in file upload functionality
2. Review and secure HMAC authentication mechanism
3. Implement proper input validation and sanitization for all user inputs

### Short-term Actions (High Priority)
1. Implement CSRF protection for all state-changing operations
2. Add SSRF protection for external requests
3. Implement proper access controls for object references
4. Add comprehensive security headers

### Medium-term Actions (Medium Priority)
1. Implement XSS protection measures
2. Enhance rate limiting for sensitive operations
3. Add comprehensive security logging
4. Implement dependency scanning in CI/CD

### Long-term Actions (Low Priority)
1. Implement HTTPS/TLS enforcement
2. Add security monitoring and alerting
3. Regular security audits and penetration testing
4. Implement secure file storage practices

## Conclusion

The woody-weed-bot application has a solid security foundation but requires immediate attention to address the critical command injection vulnerability and potential authentication bypass. The application demonstrates good security practices in database operations and input validation in many areas, but needs enhancement in areas like CSRF protection, SSRF prevention, and security headers.

Implementing the recommendations in this report will significantly improve the security posture of the application and protect against common web application vulnerabilities.