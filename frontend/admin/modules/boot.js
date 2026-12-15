/* Boot: run every module initialiser, then decide login vs dashboard. */
MDAdmin.run();
if (token && user) {
      showDashboard();
    } else {
      showLogin();
      // Signed in once on mcontrol.fyi already? Trade the fleet session for the console token.
      trySsoLogin();
    }
