
undefined4 FUN_6f3e0430(int param_1,undefined4 param_2,undefined4 param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  uint uVar5;
  int *in_ECX;
  uint uVar6;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  iVar2 = FUN_6f325fc0();
  uVar5 = *(uint *)(iVar2 + 4);
  uVar3 = (**(code **)(*piVar1 + 100))();
  FUN_6f668890();
  if (in_ECX[0x25] == 0) {
    uVar6 = 0;
    if (uVar5 != 0) {
      piVar1 = *(int **)(iVar2 + 8);
      do {
        iVar2 = *piVar1;
        if (param_1 == iVar2) {
          iVar4 = FUN_6f1cce70(uVar3,param_2);
          if (iVar4 != 0) {
            uVar5 = FUN_6f6ac3c0();
            uVar6 = FUN_6f6ad2e0();
            if (uVar5 < uVar6) {
              iVar4 = FUN_6f248ab0(iVar2,2,1);
              if (iVar4 == 0) {
                iVar4 = (**(code **)(*in_ECX + 0x308))(iVar2);
                if (iVar4 != 0) {
                  iVar4 = (**(code **)(*in_ECX + 0x304))(iVar2);
                  if (iVar4 == 0) {
                    return 0xb7;
                  }
                  uVar3 = (**(code **)(*in_ECX + 0x32c))(uVar3,iVar2);
                  return uVar3;
                }
              }
            }
          }
          return 0xdd;
        }
        uVar6 = uVar6 + 1;
        piVar1 = piVar1 + 1;
      } while (uVar6 < uVar5);
    }
  }
  uVar3 = FUN_6f3df550(param_1,param_2,param_3);
  return uVar3;
}

