Feature: The tracker's pages are drawn with the stylesheet the tracker serves

  The tracker keeps the look it had before it was carried into tracker18. Its pages are
  drawn with the one stylesheet the tracker serves itself.

  Scenario: The Projects page is drawn with the stylesheet the tracker serves at /style.css
    Given the tracker is started from its folder on no saved data
    When the address "http://127.0.0.1:8018/" is opened in the browser
    Then the page is drawn with the stylesheet the tracker serves at "/style.css"
