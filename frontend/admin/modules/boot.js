/* Boot: run every module initialiser, then decide login vs dashboard. */
if (token && user) {
      MDAdmin.run();
      showDashboard();
    } else {
      showLogin();
      // Fleet single sign-on (kanban t_c0c153f8): signed in once on mcontrol.fyi already? Trade
      // the fleet session for the console token FIRST, then initialise the modules — running them
      // before the token exists made every module's first fetch answer 401 (measured).
      trySsoLogin().then(function (ok) {
        if (!ok) return;
        MDAdmin.run();
        showDashboard();
      });
    }
