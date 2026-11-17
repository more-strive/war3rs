
undefined4 FUN_6f0f5100(uint param_1,uint param_2)

{
  int iVar1;
  uint *puVar2;
  int iVar3;
  int iVar4;
  uint uVar5;
  int in_ECX;
  uint uVar6;
  uint uVar7;
  
  iVar3 = *(int *)(in_ECX + 0x1c);
  if ((((*(uint *)(iVar3 + 0x3c) <= param_1) || (*(uint *)(iVar3 + 0x40) <= param_2)) ||
      (puVar2 = (uint *)(*(int *)(iVar3 + 0x28) + (*(uint *)(iVar3 + 0x3c) * param_2 + param_1) * 4)
      , puVar2 == (uint *)0x0)) ||
     (uVar7 = *puVar2, (uVar7 & *(uint *)(in_ECX + 0xa4) & 0xff000000) != 0)) {
    *(undefined4 *)(in_ECX + 0xd0) = 1;
    return 0;
  }
  uVar7 = uVar7 & 0xffffff;
  if (uVar7 == 0xffffff) {
    return 1;
  }
  *(int *)(iVar3 + 0xb4) = *(int *)(iVar3 + 0xb4) + 1;
  iVar3 = *(int *)(iVar3 + 0xb4);
  do {
    iVar4 = *(int *)(*(int *)(in_ECX + 0x1c) + 0x78);
    uVar5 = *(uint *)(iVar4 + uVar7 * 8);
    iVar1 = uVar7 * 8;
    uVar6 = uVar5 & 0xff000000;
    uVar7 = uVar5 & 0xffffff;
    if (uVar6 != 0x2000000) {
      iVar1 = *(int *)(iVar4 + iVar1 + 4);
      if (((*(int *)(iVar1 + 0x38) != -1) && ((*(byte *)(iVar1 + 0x37) & 1) != 0)) &&
         ((*(int *)(iVar1 + 0x38) != iVar3 && (*(int *)(iVar1 + 0x38) = iVar3, uVar6 == 0x1000000)))
         ) {
        if (iVar1 == *(int *)(in_ECX + 0xa8)) {
          *(undefined4 *)(in_ECX + 0xcc) = 1;
        }
        if ((((*(uint *)(iVar1 + 0x40) & 0x8fffffff) == 0) &&
            ((*(int *)(in_ECX + 0xd4) != 0 || ((*(uint *)(iVar1 + 0x40) & 0x60000000) == 0)))) &&
           ((*(uint *)(iVar1 + 0x34) & *(uint *)(in_ECX + 0xa4) & 0xffffff) != 0)) {
          *(undefined4 *)(in_ECX + 0xd0) = 1;
          return 0;
        }
      }
    }
    if (uVar7 == 0xffffff) {
      return 1;
    }
  } while( true );
}

