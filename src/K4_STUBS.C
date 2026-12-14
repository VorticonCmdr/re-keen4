/* TEMPORARY Stage-6 stub module: defines remaining undefined data symbols and
   the 14 hard function refs so the EXE LINKS for diagnostics. NOT byte-exact --
   data lands in this module's DGROUP slot, not the image offsets. Each symbol is
   replaced by real per-module data (Stage 5) to reach RESULT: MATCH. */

/* ---- data stubs (tentative, wrong position) ---- */
char cfg_c6c5[2];
char g_c63d[2];
char g_c63f[2];
char g_cb37[2];
long g_cb39;
char g_cb3d[4];	/* CB3D..CB40 = 4B (fills CB3F gap; next g_cb41@CB41) */
char g_cb41[124];
char g_cbbd[74];
char g_lastobj[1];
char g_objfreelist[1];

/* ---- function stubs ---- */
