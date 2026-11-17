
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f7e3710(int param_1)

{
  char *pcVar1;
  char cVar2;
  undefined4 in_ECX;
  undefined1 local_10c [260];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  FUN_6f7e2d20(in_ECX,param_1);
  pcVar1 = (char *)(param_1 + 1);
  _DAT_00000020 = 0;
  cVar2 = *pcVar1;
  do {
    if (cVar2 == ')') {
      switch(pcVar1[1]) {
      case 'B':
        uRam00000038 = 8;
        FUN_6f771125();
        return;
      case 'C':
        uRam00000038 = 3;
        break;
      case 'H':
        uRam00000038 = 7;
        FUN_6f771125();
        return;
      case 'I':
        uRam00000038 = 4;
        FUN_6f771125();
        return;
      case 'R':
        uRam00000038 = 5;
        FUN_6f771125();
        return;
      case 'S':
        uRam00000038 = 6;
        FUN_6f771125();
        return;
      case 'V':
        uRam00000038 = 0;
        FUN_6f771125();
        return;
      }
      FUN_6f771125();
      return;
    }
    if (cVar2 == '\0') {
      Ordinal_578(local_10c,0x104,"function \'%s\' has bad signature");
      FUN_6f771125();
      return;
    }
    if (cVar2 != 'V') {
      _DAT_00000020 = _DAT_00000020 + 1;
    }
    cVar2 = *pcVar1;
    if (cVar2 == 'H') {
      do {
        if (cVar2 == ';') break;
        cVar2 = pcVar1[1];
        pcVar1 = pcVar1 + 1;
      } while (cVar2 != '\0');
    }
    cVar2 = pcVar1[1];
    pcVar1 = pcVar1 + 1;
  } while( true );
}

