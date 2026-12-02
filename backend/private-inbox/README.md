# Private Inbox deployment

The Worker receives the public contact form and creates an issue in the private GitHub repository Navaja-Labs/Private-Inbox. Never put the GitHub token in the public website.

## Setup
1. In the Navaja-Labs organization, create a repository named Private-Inbox and set visibility to **Private**. Grant access only to trusted collaborators.
2. Create a GitHub fine-grained personal access token restricted to that repository, with **Issues: Read and write** permission.
3. In Cloudflare, create a Worker named navaja-private-inbox and deploy worker.js.
4. Add a Worker secret named GITHUB_TOKEN containing the token. Do not expose it in website code or plain-text settings.
5. Configure Cloudflare rate limiting (recommended: 5 requests per 10 minutes per IP). The Worker only allows the official Pages origin.
6. Copy the deployed workers.dev URL into the endpoint constant in /contact/index.html, replacing the placeholder.
7. Submit a test message and verify that it appears only in the private repository. Check that non-members cannot view the repository.

## Privacy and security
- The site contains no GitHub credential.
- The Worker validates input lengths and email format and includes a honeypot field.
- CORS is not authentication; rate limiting is still required. Consider Cloudflare Turnstile if abuse occurs.
- Every member of the private repository can read submitted messages and reply email addresses. Give access only to trusted maintainers.
- Do not submit passwords, payment details, or other highly sensitive information.
