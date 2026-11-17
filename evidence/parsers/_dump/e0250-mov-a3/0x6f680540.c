
uint FUN_6f680540(int param_1,undefined4 param_2,int param_3)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  int in_ECX;
  uint uVar4;
  
  if (param_1 == 0xd0005) {
    return 0;
  }
  if (param_1 == 0xd0004) {
    return -(uint)((*(uint *)(in_ECX + 0x5c) & 0x100) != 0) & 0xdd;
  }
  uVar4 = 0xdd;
  if ((*(uint *)(in_ECX + 0x1e0) & *(uint *)(in_ECX + 0x1dc)) != 0xffffffff) {
    piVar1 = (int *)FUN_6f044150();
    while (piVar1 != (int *)0x0) {
      iVar2 = (**(code **)(*piVar1 + 0xa0))();
      if (param_3 == iVar2) {
        uVar3 = (**(code **)(*piVar1 + 0x264))(param_1,param_2,3);
        if (uVar3 == 0) {
          if (piVar1[0x10] < 1) {
            if ((piVar1[0xf] < 1) && (piVar1[0x11] < 1)) {
              return 0;
            }
            uVar3 = 0xb9;
          }
          else {
            uVar3 = 0xdd;
          }
        }
      }
      else {
        uVar3 = 0xdd;
      }
      if ((int)uVar3 < (int)uVar4) {
        uVar4 = uVar3;
      }
      if ((piVar1[10] & piVar1[9]) == 0xffffffff) {
        return uVar4;
      }
      piVar1 = (int *)FUN_6f044150();
    }
  }
  return uVar4;
}

