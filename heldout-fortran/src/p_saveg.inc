  ! Savegames are not implemented.
  subroutine G_DoSaveGame()
    gameaction = ga_nothing
    savedescription = ' '
    call set_message(consoleplayer, 'Savegames are not supported.')
  end subroutine
  subroutine G_DoLoadGame()
    gameaction = ga_nothing
  end subroutine
