
void FUN_6f662bf0(undefined4 param_1,int param_2,undefined4 param_3)

{
  int iVar1;
  int in_ECX;
  
  if ((*(uint *)(in_ECX + 0x5c) & 0x100) == 0) {
    if (0 < *(int *)(in_ECX + 0x198)) {
      if (param_2 == 0) {
        FUN_6f674540(param_1,1,param_3);
        return;
      }
      FUN_6f656750();
      FUN_6f675d60(param_1);
      return;
    }
    iVar1 = FUN_6f67dbb0(param_1);
    if (iVar1 == 0) {
      if (param_2 != 0) {
        FUN_6f655ee0();
        FUN_6f675d60(param_1);
        return;
      }
      FUN_6f6568b0();
      if ((((*(uint *)(in_ECX + 0x1a0) & *(uint *)(in_ECX + 0x19c)) != 0xffffffff) &&
          (iVar1 = FUN_6f044150(), iVar1 != 0)) && ((*(byte *)(iVar1 + 0x20) & 8) != 0)) {
        FUN_6f6772e0();
      }
      FUN_6f674540(param_1,0,param_3);
    }
    else if (param_2 != 0) {
      FUN_6f656750();
      return;
    }
  }
  return;
}

