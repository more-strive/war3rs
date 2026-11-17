
undefined4 FUN_6f343dd0(int param_1)

{
  int *piVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  int in_ECX;
  bool bVar5;
  undefined4 local_1c;
  undefined4 local_18;
  int local_10;
  uint local_c;
  int local_8;
  
  if (*(int *)(in_ECX + 0x2c) != 0) {
    return 0;
  }
  iVar3 = FUN_6f34f3a0();
  piVar1 = *(int **)(iVar3 + 0x1b4);
  local_10 = iVar3;
  if (piVar1 == (int *)0x0) {
    local_8 = 0;
    local_c = 0;
  }
  else {
    local_8 = (**(code **)(*piVar1 + 0x18))();
    local_c = (**(code **)(*piVar1 + 0x20))();
  }
  uVar2 = *(uint *)(param_1 + 8);
  if (uVar2 < 0x21) {
    if (uVar2 != 0x20) {
      switch(uVar2) {
      case 1:
      case 2:
      case 4:
      case 5:
      case 6:
      case 8:
      case 9:
      case 10:
        goto switchD_6f343e4d_caseD_1;
      default:
        return 0;
      }
    }
    FUN_6f347210();
    return 0;
  }
  if (uVar2 < 0x400500ce) {
    if (uVar2 != 0x400500cd) {
      if (uVar2 != 0x22) {
        return 0;
      }
      FUN_6f347330(1);
      return 1;
    }
    iVar4 = FUN_6f3436b0();
    if (iVar4 != 0) {
      return 0;
    }
    if (*(int *)(iVar3 + 0x1ac) == 0) {
      return 0;
    }
    if (*(int *)(in_ECX + 0x5c) != 0) {
      return 0;
    }
    iVar3 = *(int *)(param_1 + 0x2c) / 0x78;
    if ((iVar3 < 0) && (*(int *)(in_ECX + 0x20) != 0)) {
      FUN_6f343bc0(*(int *)(in_ECX + 0x20) + -1);
      return 0;
    }
    if (iVar3 < 1) {
      return 0;
    }
    FUN_6f343bc0(*(int *)(in_ECX + 0x20) + 1);
    return 0;
  }
  if (2 < uVar2 + 0xbff9ff9c) {
    return 0;
  }
  iVar4 = FUN_6f3436b0();
  if (iVar4 != 0) {
    return 0;
  }
  if (*(int *)(iVar3 + 0x1ac) == 0) {
    return 0;
  }
  if (local_c != 0) {
    return 0;
  }
  bVar5 = uVar2 == 0x40060064;
  local_c = (uint)(uVar2 == 0x40060066);
  local_8 = FUN_6f0576f0();
  iVar3 = FUN_6f0576f0();
  if (bVar5) {
    if (*(int *)(*(int *)(local_10 + 0x24c) + 0xa0) != 0) {
      return 1;
    }
LAB_6f343ffc:
    iVar4 = *(int *)(param_1 + 0x10);
    if (iVar4 < 0x205) {
      if (iVar4 == 0x204) {
        FUN_6f342730(4,bVar5,*(undefined4 *)(in_ECX + 0x500),0);
        return 1;
      }
      switch(iVar4) {
      case 0x103:
      case 0x105:
      case 0x107:
      case 0x109:
        goto switchD_6f343e4d_caseD_3;
      }
    }
    else {
      if (iVar4 == 0x205) {
        FUN_6f342730(1,bVar5,*(undefined4 *)(in_ECX + 0x500),0);
        return 1;
      }
      if (iVar4 == 0x206) {
        FUN_6f342730(8,bVar5,*(undefined4 *)(in_ECX + 0x500),0);
        return 1;
      }
      if (iVar4 == 0x207) {
        FUN_6f342730(2,bVar5,*(undefined4 *)(in_ECX + 0x500),0);
        return 1;
      }
    }
  }
  else if (local_c != 0) goto LAB_6f343ffc;
  iVar4 = *(int *)(param_1 + 0x10);
  if (iVar4 < 0x209) {
    if (iVar4 == 0x208) {
      if (*(int *)(in_ECX + 0x5c) != 0) {
        return 0;
      }
      if ((bVar5) && (*(int *)(in_ECX + 0x24) == 0)) {
        FUN_6f343c00(1,0x3f000000);
        return 1;
      }
      if (local_c == 0) {
        return 1;
      }
      bVar5 = *(int *)(in_ECX + 0x24) == 1;
LAB_6f3442fc:
      if (!bVar5) {
        return 1;
      }
LAB_6f3442fe:
      FUN_6f343c00(0,0x3f000000);
      return 1;
    }
    if (iVar4 < 0x110) {
      if (iVar4 == 0x10f) {
        if (local_c == 0) {
          return 0;
        }
        if (*(int *)(in_ECX + 0x24) != 2) {
          return 0;
        }
        goto LAB_6f3442fe;
      }
      if (iVar4 == 0x20) {
        if (!bVar5) {
          return 1;
        }
        FUN_6f344350();
        return 1;
      }
      if (iVar4 == 0x101) {
        if (local_c == 0) {
          return 0;
        }
        if (*(int *)(in_ECX + 0x24) != 1) {
          return 0;
        }
        goto LAB_6f3442fe;
      }
    }
    else if (iVar4 == 0x202) {
      if (!bVar5) {
        return 1;
      }
      FUN_6f343c40();
      return 1;
    }
  }
  else {
    if (iVar4 == 0x209) {
      if (*(int *)(in_ECX + 0x5c) != 0) {
        return 0;
      }
      if ((bVar5) && (*(int *)(in_ECX + 0x24) == 0)) {
        FUN_6f343c00(2,0x3f000000);
        return 1;
      }
      if (local_c == 0) {
        return 1;
      }
      bVar5 = *(int *)(in_ECX + 0x24) == 2;
      goto LAB_6f3442fc;
    }
    if (iVar4 == 0x20c) {
      if (local_c != 0) {
        return 0;
      }
      if (*(int *)(in_ECX + 0x5c) != 0) {
        return 0;
      }
      FUN_6f343bc0(*(int *)(in_ECX + 0x20) + 1);
      return 1;
    }
    if (iVar4 == 0x20d) {
      if (local_c != 0) {
        return 0;
      }
      if (*(int *)(in_ECX + 0x5c) != 0) {
        return 0;
      }
      if (*(int *)(in_ECX + 0x20) == 0) {
        return 1;
      }
      FUN_6f343bc0(*(int *)(in_ECX + 0x20) + -1);
      return 1;
    }
  }
  if (((bVar5) && (iVar4 == *(int *)(in_ECX + 0x484))) && ((local_8 != 0 || (iVar3 != 0)))) {
    FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
    iVar3 = FUN_6f2725e0();
    if (iVar3 == 0) {
      return 1;
    }
    FUN_6f666d50(&local_1c,0);
    FUN_6f346440(local_1c,local_18);
    return 1;
  }
switchD_6f343e4d_caseD_3:
  return 0;
switchD_6f343e4d_caseD_1:
  if (*(int *)(param_1 + 0x10) != 0) {
    iVar4 = FUN_6f3436b0();
    if (iVar4 != 0) {
      return 0;
    }
    if (*(int *)(in_ECX + 0x30) != 0) {
      return 0;
    }
    if (*(int *)(iVar3 + 0x1ac) == 0) {
      return 0;
    }
    if (local_8 != 0) {
      return 0;
    }
    if (*(int *)(param_1 + 0x10) != 0) {
      if (*(int *)(*(int *)(iVar3 + 0x24c) + 0xa0) != 0) {
        return 1;
      }
      if ((*(int *)(param_1 + 0x10) != 0) && (iVar3 = FUN_6f374ae0(), iVar3 != 0)) {
        return 1;
      }
    }
  }
  FUN_6f342730(*(undefined4 *)(param_1 + 8),*(undefined4 *)(param_1 + 0x10),
               *(undefined4 *)(in_ECX + 0x4fc),1);
  return 1;
}

