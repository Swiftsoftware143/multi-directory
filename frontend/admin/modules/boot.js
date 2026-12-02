/* Boot: run every module initialiser, then decide login vs dashboard. */
MDAdmin.run();
if (token && user) {
      showDashboard();
    } else {
      showLogin();
    }
