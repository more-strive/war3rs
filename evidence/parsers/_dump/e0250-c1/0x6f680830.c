
int FUN_6f680830(undefined4 param_1,undefined4 param_2,int param_3,undefined4 param_4)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  int iVar3;
  
  iVar3 = 0xdd;
  if ((*(uint *)(in_ECX + 0x1e0) & *(uint *)(in_ECX + 0x1dc)) != 0xffffffff) {
    piVar1 = (int *)FUN_6f044150();
    while (piVar1 != (int *)0x0) {
      iVar2 = (**(code **)(*piVar1 + 0xa0))();
      if (param_3 == iVar2) {
        iVar2 = (**(code **)(*piVar1 + 0x260))(param_1,param_2,param_4,3);
        if (iVar2 == 0) {
          if (piVar1[0x10] < 1) {
            if ((piVar1[0xf] < 1) && (piVar1[0x11] < 1)) {
              return 0;
            }
            iVar2 = 0xb9;
          }
          else {
            iVar2 = 0xdd;
          }
        }
        else if (iVar2 == 0xdc) {
          DAT_6fbec278 = 1;
        }
      }
      else {
        iVar2 = 0xdd;
      }
      if (iVar2 < iVar3) {
        iVar3 = iVar2;
      }
      if ((piVar1[10] & piVar1[9]) == 0xffffffff) {
        return iVar3;
      }
      piVar1 = (int *)FUN_6f044150();
    }
  }
  return iVar3;
}

