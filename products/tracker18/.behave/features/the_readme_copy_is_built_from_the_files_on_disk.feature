Feature: The copy the README scenarios type in is built from the files on disk

  The README scenarios type the README's commands in a copy of the repository that holds the
  tracker. The copy is built from the files as they stand on disk, so a README edit not yet saved to
  history is what a scenario types, and a file deleted from disk is not in the copy, even while the
  deletion is not staged and the index still lists the file.

  These scenarios prove that construction in a throwaway repository of their own, never in the
  checkout they were started from: it holds a tracker folder with a README and one more file, and a
  file at its top, and it is edited and deleted from after it was saved.

  Background:
    Given a throwaway repository that holds a tracker folder, a file at its top and a saved README
    And the throwaway repository's README is edited and the edit is not saved to history
    And a file the throwaway repository lists is deleted from disk and the deletion is not staged
    And a file in the throwaway repository that was never staged

  Scenario: The copy holds the README as it is on disk
    When a copy of the throwaway repository is built for the README scenarios
    Then the copy's README is the edited one

  Scenario: The copy holds no file the disk no longer holds
    When a copy of the throwaway repository is built for the README scenarios
    Then the copy holds no file that was deleted from disk

  Scenario: The copy is the whole repository, and holds only what was staged
    When a copy of the throwaway repository is built for the README scenarios
    Then the copy holds the file at the repository's top and the tracker folder's other files
    And the copy holds no file that was never staged

  Scenario: The copy is made in the scratch folder, and the repository it was built from is left as it was
    When a copy of the throwaway repository is built for the README scenarios
    Then the copy is cloned from a folder of its own inside the scenario's scratch folder, not from the repository it was built from
    And the repository the copy was built from holds exactly what it held before
